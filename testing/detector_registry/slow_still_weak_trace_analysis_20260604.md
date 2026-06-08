# Slow Still Weak Trace Analysis - 2026-06-04

Goal: classify the current slow-still tail for the v113 production-shaped
detector and identify which cheaper evidence paths can plausibly replace full
weak-rescue trace.

## Baseline

Binary:
`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diffid_dedup_profile_neon_20260604_codex_v113`

SHA:
`f612eebf0e10dc1fb8d1db663f231fe67e20c60158efd34847b2de2ec3f2e613`

Focused manifest:
`/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest_tail_focus_v93_20260604_codex.csv`

Profile args:
`--profile cm5-universal-3000 --roi-quad-workers 4 --roi-quads-parallel-lpt`

Deep output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v113_deep_slow_stills_20260604_codex`

Result:

- robot detections: `3018`
- still quality: `10 OK / 1 LOW`
- remaining quality miss: `cap002`, missing explicit ID `0`
- combined avg/P50/P95/max: `1.425 / 1.082 / 2.250 / 13.759 ms`
- still avg/P50/P95/max: `9.625 / 9.905 / 13.759 / 13.759 ms`

## Stage Breakdown

The bright path is not the tail. On the slow stills, normal
`mask_prep + ccl_roi_select + roi_quads` is typically sub-2ms. The tail is
`decode_post`, specifically weak rescue.

| Label | Total | Weak Rescue | Dominant Shape |
| --- | ---: | ---: | --- |
| `j3` | `13.43 ms` | `11.98 ms` | 2 trace ROIs, `1,351,680 px` total |
| `j4` | `13.00 ms` | `10.91 ms` | 42 trace ROIs, `414,471 px` total |
| `cap021` | `10.75 ms` | `9.64 ms` | 1 full-sheet ROI, `921,600 px` |
| `cap002` | `10.96 ms` | `9.78 ms` | 1 full-sheet ROI, `921,600 px` |
| `m2` | `5.74 ms` | `4.96 ms` | 1 ROI, `307,200 px` |
| `cap010` | `9.64 ms` | `7.73 ms` | 1 ROI, `662,400 px` |
| `cap001` | `12.42 ms` | `9.77 ms` | 2 trace ROIs, `1,013,760 px` total |
| `c3` | `8.31 ms` | `7.30 ms` | 2 trace ROIs, `1,013,760 px` total |

`cap002` trace detail:

- `weak_rescue_mask`: `1.54 ms`
- `weak_rescue_proposal`: `0.69 ms`
- `weak_rescue_trace`: `6.23 ms`
- `weak_rescue_contour`: `5.54 ms`
- `weak_rescue_contour_raster_follow`: `4.69 ms`
- `weak_rescue_decode`: `0.11 ms`

Conclusion: decode is cheap. The expensive operation is full-sheet contour/raster
trace over dim weak masks.

## Controls

No weak rescue:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/probe_v113_no_weak_rescue_focus_20260604_codex`
- still avg/P50/P95/max: `1.132 / 1.085 / 1.996 / 1.996 ms`
- combined max: `3.431 ms`
- robot detections: `2999`
- still quality: `0 OK / 11 LOW`

This proves the bright path is close to the latency target but does not provide
enough dim-still quality.

Sparse pretrace-only:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/probe_v113_sparse_pretrace_only_focus_20260604_codex`
- robot detections: `3018`
- still quality: `10 OK / 1 LOW`
- still avg/P50/P95/max: `10.274 / 9.910 / 21.259 / 21.259 ms`

Rejected. Existing sparse pretrace does not replace full trace and worsens the
tail.

## Cheap Evidence Diagnostic

Direct per-still diagnostic output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v113_pretrace_diag_slow_stills_20260604_codex`

Diagnostic args added to v113:
`--weak-rescue-sparse-run-roi-proposal --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 999 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate --weak-rescue-sparse-run-component-robust-extrema-prefer-first --weak-rescue-sparse-run-component-raw-project-quads`

Decoded pretrace signal:

| Label | Cheap Pretrace Decoded IDs | Full Weak Trace IDs |
| --- | ---: | ---: |
| `c3` | `20` | `19` |
| `j3` | `1` | `31` |
| `j4` | `3` | `30` |
| `cap001` | `1` | `30` |
| `cap002` | `0` | `36` |
| `cap010` | `0` | `29` |
| `cap021` | `0` | `29` |
| `m2` | `0` | `30` |

Interpretation:

- Cheap sparse extrema is promising for `c3`.
- It does not see the full-sheet cases where most latency is spent.
- Adding sparse candidates into the full path regressed quality in the
  diagnostic full gate (`cap001` duplicate/low-unique, `cap016` high count), so
  sparse component quads cannot be promoted as-is.

## Bounded Trace Mitigations

Trim frame/edge ROIs, pad 48:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/probe_trim_frame_edge_20260604_codex`
- robot detections: `3018`
- still quality: `10 OK / 1 LOW`
- still avg/P50/P95/max: `9.299 / 9.542 / 12.955 / 12.955 ms`

Parallel full large trace:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_parallel_full_trace_v114`
- robot detections: `3018`
- still quality: `10 OK / 1 LOW`
- still avg/P50/P95/max: `9.312 / 9.635 / 14.289 / 14.289 ms`

Trim pad 48 plus parallel full trace:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/probe_v113_trim_parallel_full_trace_focus_20260604_codex`
- robot detections: `3018`
- still quality: `10 OK / 1 LOW`
- still avg/P50/P95/max: `9.212 / 9.788 / 13.422 / 13.422 ms`

Trim pad 24 full gate:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/probe_v113_trim_pad24_focus_20260604_codex`
- robot detections: `3018`
- still quality: `10 OK / 1 LOW`
- still avg/P50/P95/max: `9.288 / 9.745 / 13.877 / 13.877 ms`

Rejected as a final direction. Trimming is the best quality-preserving mitigation
so far, but it is only a small tail reduction and remains far above the sub-5ms
max target.

## Luma Patch Local Trace Rejection

The existing luma-tile patch local-trace hook has the right high-level shape:
rank tag-sized grayscale patches, trace only small local ROIs, then decode real
quads. It was tested as a possible replacement seed path before full trace.

Broad luma patch probe:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/probe_v113_luma_patch_local_trace_focus_20260604_codex`
- extra args: `--weak-rescue-luma-tile-patch-local-trace-rois --weak-rescue-luma-tile-patch-local-trace-max-rois 12 --weak-rescue-luma-tile-patch-local-trace-seed-limit 256 --weak-rescue-luma-tile-patch-local-trace-pad 40 --weak-rescue-luma-tile-patch-local-trace-min-score-x1000 0 --weak-rescue-pretrace-candidate-skip-full-min-detections 999`
- robot detections: `3019`
- still quality: `10 OK / 1 LOW`
- still avg/P50/P95/max: `26.893 / 27.492 / 39.776 / 39.776 ms`
- robot max: `36.216 ms`

Rejected. It adds major cost and still falls through to full trace.

Top-4 luma patch probe:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/probe_v113_luma_patch_top4_focus_20260604_codex`
- extra args: `--weak-rescue-luma-tile-patch-local-trace-rois --weak-rescue-luma-tile-patch-local-trace-max-rois 4 --weak-rescue-luma-tile-patch-local-trace-seed-limit 64 --weak-rescue-luma-tile-patch-local-trace-pad 24 --weak-rescue-luma-tile-patch-local-trace-min-score-x1000 5000 --weak-rescue-luma-tile-patch-local-trace-max-roi-area 50000 --weak-rescue-pretrace-candidate-skip-full-min-detections 999`
- robot detections: `3018`
- still quality: `10 OK / 1 LOW`
- still avg/P50/P95/max: `14.254 / 15.289 / 20.782 / 20.782 ms`
- robot max: `18.707 ms`

Top-4 plus existing ROI-only parallel:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/probe_v113_luma_patch_top4_parallel_focus_20260604_codex`
- robot detections: `3018`
- still quality: `10 OK / 1 LOW`
- still avg/P50/P95/max: `14.042 / 15.754 / 21.191 / 21.191 ms`
- robot max: `18.788 ms`

Parallel did not make the path viable.

Direct source diagnostic:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v113_luma_patch_top4_source_slow_stills_20260604_codex`

Top-4 luma local trace decoded:

| Label | Luma Local Trace IDs | Full Weak Trace IDs |
| --- | ---: | ---: |
| `c3` | `2` | `19` |
| `j3` | `0` | `31` |
| `j4` | `0` | `30` |
| `cap002` | `0` | `36` |
| `cap021` | `0` | `29` |

Conclusion: the current luma-patch implementation is neither cheap enough nor
useful enough. It should not be promoted or tuned as-is. A replacement needs a
different seed primitive that sees the full-sheet cases directly, not a
trace-more-local-ROIs supplement.

Direct luma-extrema injection check:

- topology output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_luma_extrema_topology_slow_stills_20260604_codex`
- patch-extrema injection output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_luma_patch_extrema_inject_top32_20260604_codex`
- local-extrema injection output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_luma_local_extrema_inject_top32_20260604_codex`

These diagnostics ran with `--disable-weak-rescue` and injected the top 32
diagnostic quads through `EIDOS_DEBUG_INJECT_QUADS`, so they answer whether the
direct luma quads decode before any slow fallback.

Patch-extrema injected detections:

| Label | Injected Decode IDs | Final IDs With Bright Path |
| --- | --- | --- |
| `j3` | none | `26;27` |
| `j4` | `27;27` | `8;9;11;27` |
| `cap002` | none | `22;26;27;28` |
| `cap021` | none | `0;1;5;6;10;11;15;16;20;21;25;26` |
| `c3` | `18;17;17;17;17` | `3;4;17;18` |

Local-extrema injected detections:

| Label | Injected Decode IDs | Final IDs With Bright Path |
| --- | --- | --- |
| `j3` | none | `26;27` |
| `j4` | `26;26;24;24;9` | `8;9;11;24;26` |
| `cap002` | none | `22;26;27;28` |
| `cap021` | `26;28;22;22;27;27;23;14;19;2` | `0;1;2;5;6;10;11;14;15;16;19;20;21;22;23;25;26;27;28` |
| `c3` | none | `3;4` |

Direct luma extrema is also rejected as a production candidate. It does not
decode the worst full-sheet cases (`j3`, `cap002`) and introduces duplicate/noisy
IDs on cases where it does decode. The issue is candidate corner quality, not
just selection or thresholding.

## Current Failure Class

Primary class:
`latency/pathological work` caused by full-sheet weak-rescue contour trace.

Secondary quality class:
`cap002` remains `bad corners / candidate quality` for explicit ID `0`; full
weak trace sees many tags but does not produce an accepted ID `0`.

Next useful implementation target:

- Replace full-sheet trace with a detector that finds tag-local quads directly
  from the weak mask/image evidence.
- The replacement must work on the full-sheet cases where sparse extrema emits
  almost no decoded IDs.
- Optimizing decode, bright mask, or existing sparse pretrace will not move the
  slow-still max enough.
