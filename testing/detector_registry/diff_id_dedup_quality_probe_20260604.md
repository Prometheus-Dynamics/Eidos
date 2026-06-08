# Diff-ID Dedup Quality Probe - 2026-06-04

Goal: improve audited still quality without accepting more still latency.

## Diagnostic Binary

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diff_id_dedup_neon_20260604_codex_v79`
- sha256: `060c41ef8227b0001f7e5ae03dfc44fc68e2348399e35f1838c4450a14d6636c`
- profile: `cm5-universal-3000`
- extra arg: `--detection-dedup-different-id-center-px 28`
- gate output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_diff28_universal_gate_20260604_codex`

The source change is opt-in. With the default value, cross-ID dedup keeps the
current production behavior.

## What Changed

The weak rescue profile uses a broad `50px` detection dedup radius. On `cap002`,
decoded weak candidates for IDs `3,4,6,7,10` were being merged away by nearby
accepted detections with different IDs before the later geometry/quality filters
could evaluate them.

This probe adds a separate cross-ID center radius. Same-ID dedup still uses the
normal radius, while different-ID candidates can use a tighter radius.

Focused `cap002` sweep:

| Variant | Total | Detections | Final IDs |
| --- | ---: | ---: | --- |
| baseline | `13462us` | 24 | missing `0;3;4;6;7;10` |
| diff-ID radius `0` | `15061us` | 29 | missing `0` |
| diff-ID radius `12` | `14317us` | 29 | missing `0` |
| diff-ID radius `20` | `14134us` | 29 | missing `0` |
| diff-ID radius `28` | `13928us` | 29 | missing `0` |
| diff-ID radius `36` | `14291us` | 29 | missing `0` |
| diff-ID radius `44` | `16151us` | 26 | missing `0;6;7;10` |

Recovered `cap002` IDs at radius `28`: `3,4,6,7,10`.

## Corner Check

Rendered overlay:

- `/tmp/eidos_v79_corner_review/overlay_v79/cap002_29_detections.png`

The recovered IDs `3,4,6,7,10` land on real tag regions and are not the sliver
garbage seen in the weak source trace. Basic quad geometry is also not worse
than nearby accepted tags in this perspective-heavy still:

- recovered ID `4` has high angle error (`49.7deg`), but accepted IDs
  `9,14,19,23,24,29` are in the same high-perspective range.
- recovered IDs `6` and `10` have side ratios `3.55` and `3.42`; accepted IDs
  `1,5,11,15,20` are in the same range.

This is enough to treat diff-ID dedup as a legitimate quality signal, not just
count inflation. It is not enough to call the final detector done because the
full still tail remains far outside budget.

## Full Gate Result

Full audited gate with radius `28`:

- robot detections: `3018` pass
- still quality: `67 OK / 1 LOW`
- remaining still failure: `cap002`, `29/30`, missing explicit ID `0`
- combined: `1.483 avg / 1.050 p50 / 2.941 p95 / 9.639 p99 / 16.669 max ms`
- robot: `1.344 avg / 1.040 p50 / 2.120 p95 / 8.921 p99 / 13.832 max ms`
- stills: `5.652 avg / 5.493 p50 / 11.455 p95 / 16.669 p99/max ms`
- rayon threads: `2`

Compared with v71, quality improves on the one failing still from `24/30` to
`29/30`, but still timing does not improve and max gets worse (`15.022ms` to
`16.669ms` on this gate).

Full audited gate with radius `20`:

- gate output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_diff20_universal_gate_20260604_codex`
- extra arg: `--detection-dedup-different-id-center-px 20`
- robot detections: `3018` pass
- still quality: `67 OK / 1 LOW`
- remaining still failure: `cap002`, `29/30`, missing explicit ID `0`
- combined: `1.481 avg / 1.044 p50 / 3.055 p95 / 9.532 p99 / 14.406 max ms`
- robot: `1.344 avg / 1.034 p50 / 2.165 p95 / 8.776 p99 / 13.222 max ms`
- stills: `5.593 avg / 5.454 p50 / 10.513 p95 / 14.406 p99/max ms`
- rayon threads: `2`

Radius `20` is the better carry-forward diagnostic than radius `28`: same
`cap002` quality gain, lower full-suite max, and lower still p95. It still does
not meet the production timing target.

## Verdict

Do not promote v79 as the production detector yet.

Keep the result as a useful quality clue:

- the detector already decodes several missing dim tags before final dedup
- cross-ID dedup was incorrectly collapsing nearby valid board tags
- improving dedup policy can recover quality with only a small focused overhead

This does not solve the latency target. The remaining work is still to replace
or bound the full weak rescue path. Carry radius `20` as the current preferred
quality candidate only after the tail path is bounded, or if a production
candidate needs this specific cross-ID dedup fix.
