# CM5 Rescue Shortcut Sweep - 2026-06-02

Purpose: test ways to reduce the still-image `decode_post` tail without introducing a second detector path. All runs below used the same CM5 artifact:

- Artifact: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- SHA256: `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- Robot input: `recording_7d7ca24f_1280x800_gray.raw`, `apriltag36h11`
- Still input: 68 files under `/var/lib/helios/eidos-opencv-neon/eidos/stills`, `apriltag16h5`
- Timing scope: detector total for both robot video and stills.

## Baselines

### Historical robot-only PGO artifacts

These are valid timing references for the robot video, but not valid still detectors for this test suite: with the current AprilTag16h5 still command they returned zero still detections.

| Artifact | SHA256 | Robot detections | Robot p50 | Robot p95 | Robot max | Still detections |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `video_aruco_component_prefilter_current_best_pgo` | `8f4d73cad792d1aa6246ea7934654d638b2c1824ed264fd58118972a5168173c` | 3000 | 899.96 us | 1.26 ms | 2.99 ms | 0 |
| `video_aruco_component_prefilter_split376_pgo` | `0ab5c64539afd4e853749a09724da865d4ab6c5169f61cef4a5f29c524ca0632` | 3000 | 901.85 us | 1.21 ms | 5.27 ms | 0 |

### Current May31 PGO profile baselines

| Profile / flags | Robot detections | Robot p50 | Robot p95 | Robot max | Still detections | Still p50 | Still p95 | Still max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `cm5-golden-3000` | 2989 | 1.23 ms | 2.01 ms | 19.47 ms | 874 | 4.19 ms | 13.62 ms | 17.80 ms |
| `cm5-universal-3000` | 3017 | 1.06 ms | 2.04 ms | 16.55 ms | 1097 | 5.20 ms | 12.83 ms | 20.04 ms |
| `cm5-universal-3000 --disable-weak-rescue --weak-rescue-detection-lattice-direct --weak-rescue-detection-lattice-max-quads 128 --weak-rescue-detection-lattice-min-seeds 3 --min-height 10 --min-area 340 --min-extent-percent 4` | 2998 | 2.56 ms | 4.45 ms | 7.56 ms | 640 | 1.12 ms | 2.48 ms | 4.21 ms |

## Root Cause

Deep timing shows the expensive still tail is the weak-rescue trace inside `decode_post`.

Examples on `cm5-universal-3000`:

| Still | Detections | Total | `decode_post` | `weak_rescue` | `weak_rescue_trace` | Weak trace area |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `cap001_1280x720` | 30 | 15.78 ms | 12.82 ms | 12.73 ms | 8.91 ms | 921600 |
| `j3_1280x960` | 30 | 18.30 ms | 17.02 ms | 16.95 ms | 11.39 ms | 1228800 |
| `c4_1280x720` | 19 | 10.71 ms | 9.86 ms | 9.79 ms | 6.71 ms | 921600 |
| `n18_640x480` | 2 | 1.58 ms | 1.29 ms | 1.28 ms | 236.44 us | 87574 |
| `cap017_1280x720` | 2 | 6.13 ms | 5.65 ms | 5.64 ms | 3.39 ms | 551509 |

The expensive class is full-frame or very-large weak-rescue ROI tracing. Mask and CCL are not the primary tail.

## Existing ROI-Bounding Experiments

All used `cm5-universal-3000` plus the listed flags.

| Variant | Extra flags | Robot detections | Robot p50 | Still detections | Still p50 | Still p95 | Still max | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| baseline | none | 3017 | 1.05 ms | 1097 | 5.30 ms | 12.86 ms | 18.92 ms | baseline |
| trim dense | `--weak-rescue-trim-frame-rois --weak-rescue-trim-pad 48` | 3017 | 1.05 ms | 1097 | 5.39 ms | 12.77 ms | 19.16 ms | reject: neutral/slower |
| trim edge | `--weak-rescue-trim-frame-rois --weak-rescue-trim-edge-rois --weak-rescue-trim-pad 48` | 3017 | 1.04 ms | 1097 | 5.41 ms | 13.00 ms | 19.05 ms | reject: neutral/slower |
| split half | `--weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 96` | 3017 | 1.06 ms | 1095 | 5.24 ms | 11.21 ms | 21.38 ms | reject: loses detections and worsens max |
| split grid | `--weak-rescue-split-full-roi --weak-rescue-split-full-roi-tile-width 384 --weak-rescue-split-full-roi-tile-height 320 --weak-rescue-split-full-roi-overlap 64` | 3017 | 1.06 ms | 1074 | 5.57 ms | 15.75 ms | 17.14 ms | reject: loses detections and worsens p50/p95 |

## Component Shortcut Experiments

These use existing weak-rescue component-derived quads before full trace. They are not a second detector; they are alternate proposals inside the same weak-rescue path. However, grid/lattice variants make board/grid-shape assumptions and are not accepted as production-generic under the arbitrary-real-scene rule unless redesigned as local evidence only.

| Variant | Extra flags | Robot detections | Robot p50 | Still detections | Still p50 | Still p95 | Still max | High-count cases | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| bbox, skip 18 | `--weak-rescue-component-bbox-quads --weak-rescue-component-bbox-skip-full-min-detections 18` | 3017 | 1.06 ms | 1083 | 3.96 ms | 11.32 ms | 17.68 ms | none observed | reject: faster but loses 14 detections |
| project, skip 18 | `--weak-rescue-component-project-quads --weak-rescue-component-project-multi --weak-rescue-component-project-x100 150 --weak-rescue-component-project-skip-full-min-detections 18` | 3017 | 1.07 ms | 1070 | 5.15 ms | 13.07 ms | 19.13 ms | none observed | reject |
| perimeter, skip 18 | `--weak-rescue-component-perimeter-quads --weak-rescue-component-perimeter-multi --weak-rescue-component-perimeter-skip-full-min-detections 18` | 3017 | 1.05 ms | 1099 | 4.53 ms | 12.10 ms | 18.11 ms | not checked in that run | investigate only |
| pca, skip 18 | `--weak-rescue-component-pca-quads --weak-rescue-component-pca-multi --weak-rescue-component-pca-skip-full-min-detections 18` | 3017 | 1.06 ms | 1075 | 5.16 ms | 13.32 ms | 18.09 ms | none observed | reject |
| grid, skip 18 | `--weak-rescue-component-grid-quads --weak-rescue-component-grid-multi --weak-rescue-component-grid-skip-full-min-detections 18` | 3017 | 1.05 ms | 1061 | 5.16 ms | 11.22 ms | 17.88 ms | none observed | reject |
| lattice multi, skip 18 | `--weak-rescue-component-lattice-quads --weak-rescue-component-lattice-multi --weak-rescue-component-lattice-preset 1 --weak-rescue-component-lattice-skip-full-min-detections 18` | 3017 | 1.06 ms | 1116 | 4.63 ms | 11.14 ms | 18.31 ms | `j4=34` | reject for production: over-count and grid assumption |
| lattice no-multi, skip 30 | `--weak-rescue-component-lattice-quads --weak-rescue-component-lattice-preset 1 --weak-rescue-component-lattice-skip-full-min-detections 30` | 3017 | 1.07 ms | 1098 | 4.93 ms | 12.43 ms | 18.37 ms | none observed | diagnostic only: small clean gain but grid assumption |
| perimeter, skip 30 | `--weak-rescue-component-perimeter-quads --weak-rescue-component-perimeter-multi --weak-rescue-component-perimeter-skip-full-min-detections 30` | 3017 | 1.06 ms | 1098 | 5.37 ms | 11.41 ms | 18.51 ms | `j1=33` | reject: over-count |
| bbox, skip 30 | `--weak-rescue-component-bbox-quads --weak-rescue-component-bbox-skip-full-min-detections 30` | 3017 | 1.07 ms | 1097 | 5.17 ms | 13.15 ms | 19.35 ms | none observed | reject: not better |

## Worst Offenders

Baseline universal still worst p50 cases:

- `j3_1280x960`: 30 detections, 18.92 ms
- `j2_1280x960`: 30 detections, 15.38 ms
- `cap001_1280x720`: 30 detections, 13.15 ms
- `c1_1280x720`: 20 detections, 12.86 ms
- `j4_1280x960`: 30 detections, 12.85 ms
- `c4_1280x720`: 19 detections, 10.75 ms
- `c3_1280x720`: 19 detections, 10.71 ms
- `c9_1280x720`: 19 detections, 10.69 ms

Persistent low-detection stills across the universal family:

- `cap005`: 4
- `cap006`: 4
- `cap017`: 2
- `cap018`: 6
- `cap019`: 6
- `n13`: 4
- `n14`: 4
- `n15`: 4
- `n16`: 2
- `n17`: 2
- `n18`: 2
- `n19`: 1
- `n20`: 1
- `n23`: 4
- `n24`: 2
- `n25`: 1

## Current Standing

Accepted production baseline for this pass remains `cm5-universal-3000` on the May31 PGO artifact:

- Robot: 3017 detections, p50 about 1.05-1.06 ms.
- Stills: 1097 detections, p50 about 5.2-5.3 ms, p95 about 12.8 ms.
- Root cause: full-frame/large-ROI weak-rescue tracing.

No tested existing flag combination is accepted as a production improvement yet.

Most promising next implementation branch:

- Replace full-frame weak-rescue trace with component-local proposals that do not assume board/grid layout.
- Candidate starting point: perimeter-style component proposals, because they improved recall in one run but over-counted at higher threshold. The fix needs stricter local geometric dedup/quality, not board prediction and not global ID-grid assumptions.
- Measure every candidate with robot + full still suite + worst offenders + high-count cases.

## Component Coverage Guard Candidate

Patch tested after this registry entry:

- Added flag: `--weak-rescue-component-skip-full-min-coverage-x100`
- Intent: a component shortcut may skip full weak-rescue trace only when its added detections cover enough eligible weak-rescue components. This is local component evidence, not board/grid prediction.
- Build command: `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --bin video_aruco_component_prefilter --features rayon --target aarch64-unknown-linux-musl`
- Artifact: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_component_coverage_guard_20260602`
- SHA256: `08f44e0cee9308bc3337d6398618a145fbcb61b078b3987532f41613b1e67877`
- Output directory: `/tmp/eidos_coverage_guard_compare_20260523_051556`
- Note: this artifact is a normal release build, not PGO. Compare only against its same-binary baseline.

| Variant | Extra flags | Robot detections | Robot p50 | Robot p95 | Robot max | Still detections | Still p50 | Still p95 | Still max | High-count cases | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| same-binary baseline | none | 3016 | 2.81 ms | 3.98 ms | 19.42 ms | 1097 | 6.89 ms | 18.41 ms | 21.96 ms | none | baseline |
| perimeter 18, no coverage | `--weak-rescue-component-perimeter-quads --weak-rescue-component-perimeter-skip-full-min-detections 18` | 3016 | 2.80 ms | 3.90 ms | 20.74 ms | 1089 | 6.55 ms | 15.03 ms | 23.25 ms | none | reject: loses 8 detections; `j4=26` |
| perimeter 18, coverage 60 | `--weak-rescue-component-perimeter-quads --weak-rescue-component-perimeter-skip-full-min-detections 18 --weak-rescue-component-skip-full-min-coverage-x100 60` | 3016 | 2.83 ms | 4.04 ms | 20.87 ms | 1094 | 6.86 ms | 16.02 ms | 23.20 ms | none | reject: loses 3 detections |
| perimeter 18, coverage 70 | `--weak-rescue-component-perimeter-quads --weak-rescue-component-perimeter-skip-full-min-detections 18 --weak-rescue-component-skip-full-min-coverage-x100 70` | 3016 | 2.81 ms | 3.94 ms | 20.02 ms | 1094 | 6.83 ms | 16.21 ms | 20.97 ms | none | reject: loses 3 detections |
| perimeter 24, coverage 70 | `--weak-rescue-component-perimeter-quads --weak-rescue-component-perimeter-skip-full-min-detections 24 --weak-rescue-component-skip-full-min-coverage-x100 70` | 3016 | 2.81 ms | 3.90 ms | 19.67 ms | 1094 | 6.90 ms | 17.46 ms | 22.45 ms | none | reject: loses 3 detections and no p50 win |

Coverage guard verdict:

- Keep the guard patch as useful safety infrastructure for future component shortcut experiments.
- Do not promote any perimeter shortcut tested here to production.
- The guard fixed the obvious partial-result acceptance class (`j4` no longer drops to 26 in guarded runs), but the local perimeter proposal itself is still too weak: guarded variants lose three aggregate still detections and do not materially improve p50.
- Next branch should improve component-local quad quality before attempting skip-full again. The shortcut must recover the same IDs as full trace on the board stills before it can be considered for PGO timing.

## Boundary Extrema Shortcut Sweep

Boundary extrema uses the compact high-pass run boundary already produced inside weak rescue and proposes one extrema quad per weak-rescue ROI. This is local image evidence, not board layout prediction.

First pass artifact:

- Artifact: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_component_coverage_guard_20260602`
- SHA256: `08f44e0cee9308bc3337d6398618a145fbcb61b078b3987532f41613b1e67877`
- Output directory: `/tmp/eidos_boundary_full_sweep_20260523_052026`
- Note: normal release build, not PGO. Compare only against its same-binary baseline.

| Variant | Extra flags | Robot detections | Robot p50 | Robot p95 | Robot p99 | Robot max | Still detections | Still p50 | Still p95 | Still max | Detection deltas | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| same-binary baseline | none | 3016 | 2.81 ms | 4.01 ms | 11.32 ms | 19.48 ms | 1097 | 6.94 ms | 16.76 ms | 22.85 ms | none | baseline |
| boundary extrema 18 | `--weak-rescue-component-boundary-quads --weak-rescue-component-boundary-extrema --weak-rescue-component-boundary-skip-full-min-detections 18` | 3016 | 2.81 ms | 4.03 ms | 11.36 ms | 20.03 ms | 1096 | 6.67 ms | 14.28 ms | 21.68 ms | `cap008: 20 -> 19` | reject: loses a detection |
| boundary extrema 24 | `--weak-rescue-component-boundary-quads --weak-rescue-component-boundary-extrema --weak-rescue-component-boundary-skip-full-min-detections 24` | 3016 | 2.82 ms | 4.04 ms | 11.82 ms | 20.35 ms | 1097 | 7.16 ms | 14.22 ms | 22.07 ms | none | reject: count-preserving, but worsens p50 and robot tail |

Worst stills:

- baseline: `j3=22.85 ms`, `j2=19.37 ms`, `j4=18.32 ms`, `cap011=16.76 ms`, `cap001=15.94 ms`.
- boundary extrema 18: `j3=21.68 ms`, `j4=19.76 ms`, `cap001=16.25 ms`, `c3=14.28 ms`, `c4=14.24 ms`.
- boundary extrema 24: `j3=22.07 ms`, `j4=21.82 ms`, `cap001=17.00 ms`, `c3=14.22 ms`, `cap021=14.10 ms`.

Follow-up patch:

- Added `weak_rescue_roi_candidate_can_skip_full`.
- Reused `--weak-rescue-component-skip-full-min-coverage-x100` for boundary shortcuts, but measured coverage against weak-rescue ROI count instead of component count.
- Intent: prevent boundary extrema from skipping full trace when it only decodes a partial ROI set.
- Artifact: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_boundary_roi_guard_20260602`
- SHA256: `593319c977bfdd470ac7b1c8f22dd6a9a25be315fa3ec7435cf03bcafcbbfa9d`
- Output directory: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/boundary_roi_guard_full_20260602`
- Build command: `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --bin video_aruco_component_prefilter --features rayon --target aarch64-unknown-linux-musl`
- Note: normal release build, not PGO. Compare only against its same-binary baseline.

| Variant | Extra flags | Robot detections | Robot p50 | Robot p95 | Robot max | Still detections | Still p50 | Still p95 | Still max | `cap008` | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| same-binary baseline | none | 3016 | 2.806 ms | 3.903 ms | 19.385 ms | 1097 | 6.869 ms | 16.898 ms | 22.147 ms | 20 | baseline |
| boundary extrema 18 | `--weak-rescue-component-boundary-quads --weak-rescue-component-boundary-extrema --weak-rescue-component-boundary-skip-full-min-detections 18` | 3016 | 2.798 ms | 3.884 ms | 20.226 ms | 1096 | 6.883 ms | 16.103 ms | 21.840 ms | 19 | reject: loses `cap008` and no p50 win |
| boundary extrema 18, ROI coverage 70 | `--weak-rescue-component-boundary-quads --weak-rescue-component-boundary-extrema --weak-rescue-component-boundary-skip-full-min-detections 18 --weak-rescue-component-skip-full-min-coverage-x100 70` | 3016 | 2.813 ms | 3.935 ms | 20.320 ms | 1097 | 7.089 ms | 16.790 ms | 28.067 ms | 20 | reject: count fixed, p50 and max worse |
| boundary extrema 18, ROI coverage 80 | `--weak-rescue-component-boundary-quads --weak-rescue-component-boundary-extrema --weak-rescue-component-boundary-skip-full-min-detections 18 --weak-rescue-component-skip-full-min-coverage-x100 80` | 3016 | 2.812 ms | 3.900 ms | 21.374 ms | 1097 | 7.320 ms | 16.542 ms | 23.451 ms | 20 | reject: count fixed, p50 and robot tail worse |

Boundary ROI guard verdict:

- The ROI coverage guard correctly prevents the bad partial skip on `cap008`.
- Once the count loss is fixed, the shortcut no longer improves the required still p50; it mainly trades some p95 reduction for worse p50/max.
- Do not promote boundary extrema skip-full to production.
- Useful lesson: boundary extrema is a valid cheap proposal source, but using it as a skip-full replacement is too brittle. It may still be useful as an additional proposal merged before normal full trace only if its decode/post cost can be kept below the recovered trace cost.

Merge-only quality probe:

- Command flags: `--weak-rescue-component-boundary-quads --weak-rescue-component-boundary-extrema --weak-rescue-component-boundary-merge-detections`
- Output directory: `/tmp/eidos_boundary_merge_probe_20260523_052915`
- Targeted cases: `n18`, `n20`, `n24`, `n25`, `cap017`, `c3`, `c4`, `c6`, `c7`, `c8`, `cap008`, `j1`, `j4`.
- Result: no detection-count recovery on any targeted low/miss case.
- Timing examples: `n24` improved `5.23 ms -> 4.42 ms`, but `cap017` worsened `8.63 ms -> 9.18 ms`, `j1` worsened `13.70 ms -> 15.11 ms`, and `j4` worsened `19.05 ms -> 19.19 ms`.
- Verdict: reject as a quality improvement. Boundary extrema is not recovering the dim/blur misses that full trace misses.
