# Slow Still Source Attribution - 2026-06-04

Goal: analyze the current slow still tail by source attribution, not by another
pass/fail parameter tweak.

## Baseline

Best current production-shaped detector:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diffid_dedup_profile_neon_20260604_codex_v113`
- profile: `--profile cm5-universal-3000 --roi-quad-workers 4 --roi-quads-parallel-lpt`
- threads: `RAYON_NUM_THREADS=4`
- slow-still manifest: `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest_tail_focus_v93_20260604_codex.csv`
- deep timing: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v113_deep_slow_stills_20260604_codex`

Focused still timing remains unacceptable:

| Label | Total | Weak Rescue | Trace ROIs | Trace Area | Shape |
| --- | ---: | ---: | ---: | ---: | --- |
| `j3` | `13.432 ms` | `11.980 ms` | 2 | 1,351,680 | two huge sheet halves |
| `j4` | `12.998 ms` | `10.909 ms` | 42 | 414,471 | many fragments |
| `cap001` | `12.417 ms` | `9.767 ms` | 2 | 1,013,760 | two huge sheet halves |
| `cap002` | `10.960 ms` | `9.776 ms` | 1 | 921,600 | full sheet |
| `cap021` | `10.747 ms` | `9.640 ms` | 1 | 921,600 | full sheet |
| `cap010` | `9.640 ms` | `7.734 ms` | 1 | 662,400 | large sheet |
| `c3` | `8.314 ms` | `7.303 ms` | 2 | 1,013,760 | two huge sheet halves |
| `m2` | `5.735 ms` | `4.963 ms` | 1 | 307,200 | full 640x480 frame |

The bright path is not the tail. The tail is broad weak-rescue trace over large
dim masks.

## Direct Attribution Run

Output:

`/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v113_slow_still_source_attr_20260604_codex`

The run emitted:

- `EIDOS_WEAK_RESCUE_SOURCE_CSV`
- `EIDOS_WEAK_RESCUE_CANDIDATE_TOPOLOGY_CSV`
- a second pass with `EIDOS_DISABLE_WEAK_RESCUE_RUN_BOUNDARY_QUADS=1`

## ROI-Only vs Full Trace Coverage

`roi_only_trace` is fast, but it only sees a small structured subset. Full
`weak_rescue_trace` is what recovers the boards.

| Label | ROI-only unique IDs | Full weak-trace unique IDs | Full weak-trace expected miss |
| --- | ---: | ---: | --- |
| `j3` | 2 | 30 | none |
| `j4` | 2 | 30 | none |
| `cap001` | 3 | 29 | `28` |
| `cap002` | 6 | 29 | `0` |
| `cap010` | 13 | 29 | `22` |
| `cap021` | 12 | 29 | none |
| `m1` | 9 | 30 | none |
| `m2` | 9 | 30 | none |
| `m5` | 9 | 30 | none |
| `c3` | 2 | 19 | not explicit |
| `cap016` | 1 | 14 | not explicit |

Structured ROI-only examples:

- `cap021`: `0;1;5;6;10;11;15;16;20;21;25;26`
- `cap010`: `2;3;4;7;8;9;13;14;18;19;23;24;29`
- `m*`: `4;9;14;18;19;23;24;28;29`
- `j3`: `26;27`
- `j4`: `9;11`

This is important: the cheap path is not random noise. It often finds a board
edge/stripe/column. The missing piece is using those partial detections to
predict and validate the rest of the tag grid cheaply.

## Run-Boundary Result

Run-boundary quads are not the quality carrier for the slow stills.

With `EIDOS_DISABLE_WEAK_RESCUE_RUN_BOUNDARY_QUADS=1`, the final still counts
were unchanged for the important cases:

| Label | No-run-boundary result |
| --- | --- |
| `j3` | 30 unique |
| `j4` | 30 unique |
| `cap001` | 30 unique |
| `cap002` | 29 unique, still missing `0` |
| `cap010` | 30 unique |
| `cap021` | 29 unique |
| `m1/m2/m5` | 29 unique |
| `c3` | 19 unique |

The only normal attribution row where run-boundary produced an accepted ID was
`j4` ID `4`, and full weak trace also produced ID `4`. Disabling run-boundary
does not remove the quality, because full trace still does the real work.

Conclusion: run-boundary is not a replacement for broad weak-rescue trace.

## What This Means

The current detector is not slow because decode is expensive. It is slow because
it raster-traces large weak masks to recover dim boards.

The replacement should not be another rescue fallback that emits more ROIs into
the same trace path. The viable shape is:

1. Keep the bright path.
2. Use existing cheap ROI-only detections and/or luma tile-patch evidence as
   seeds.
3. Fit a board/grid hypothesis from the seed geometry when the source shape is a
   still-board case.
4. Generate predicted tag windows/quads from that model.
5. Direct-grid-decode/refine those predicted windows with bounded local contrast
   work.
6. Skip broad weak trace only after the predicted-window path satisfies the real
   unique-ID/quality gate.

This specifically targets the slow-still shape:

- `j3/j4`: recover from two known tags or a few fragments into a grid model.
- `cap010/cap021/m*`: recover from stripe/column detections into a sheet model.
- `cap002`: same sheet-model path, but still needs a separate local fix for
  missing ID `0`.

Rejected direction from this attribution:

- optimizing run-boundary quads as the main replacement.
- feeding CLAHE/global histogram output into current broad trace.
- adding more unbounded candidate trace before full trace.

## Tile-Stretch Top-K Diagnostic

Purpose: test whether the existing bounded per-tag candidate/refine diagnostics
can replace broad weak trace without assuming a board layout.

Outputs:

- percentile/dark-edge modes:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v113_tile_topk_refine_slow_stills_clean_20260604_codex`
- cheap raw/sample modes:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v113_tile_topk_cheap_modes_slow_stills_20260604_codex`

All runs used:

- v113 binary
- `--dictionary apriltag16h5`
- `--disable-weak-rescue`
- `--roi-mask-mode roi-minmax-dark`
- diagnostic CSVs only; not production detections

Result:

| Mode | Candidate Gen Avg | Candidate Gen Max | Refine Avg | Refine Max | Correct IDs / Expected | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| percentile, stride16, limit100, refine25 | `43.983 ms` | `68.956 ms` | `1.550 ms` | `2.442 ms` | `117 / 266` | reject, far too slow |
| percentile, stride24, limit80, refine25 | `39.844 ms` | `65.390 ms` | `1.691 ms` | `2.343 ms` | `99 / 266` | reject, far too slow |
| percentile, stride32, limit64, refine25 | `37.374 ms` | `59.088 ms` | `1.789 ms` | `2.401 ms` | `90 / 266` | reject, far too slow |
| raw sampled-topology, stride24, limit80, refine25 | `4.553 ms` | `6.923 ms` | `2.977 ms` | `4.188 ms` | `87 / 266` | partial signal, not enough quality or max |
| raw sampled-topology, stride32, limit64, refine25 | `3.021 ms` | `4.418 ms` | `2.833 ms` | `3.517 ms` | `82 / 266` | partial signal, not enough quality |
| raw payload-sample, stride24, limit80, refine25 | `2.858 ms` | `4.370 ms` | `2.713 ms` | `3.827 ms` | `34 / 266` | reject quality |
| raw dark-only, stride24, limit80, refine25 | `25.219 ms` | `40.890 ms` | `1.625 ms` | `2.048 ms` | `53 / 266` | reject, plane prep too slow |

Interpretation:

- The expensive part of the percentile/dark-edge variants is plane prep, not
  decode.
- The raw sampled-topology variant proves this family can be made cheap-ish, but
  the current rank/refine quality is far below the detector goal.
- The best cheap mode still exceeds the max target on full-resolution slow
  stills and recovers only about a third of expected IDs.
- This remains useful as an attention/ranking signal, but it is not a weak-trace
  replacement as currently implemented.

## Weak Trace Contour-Origin Diagnostic

Output:

`/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v113_weak_contour_origin_worst_stills_20260604_codex`

Purpose: determine whether broad weak trace spends time on many junk contours or
on scanning huge ROIs to find a small number of useful contours.

| Label | Trace ROI Shape | Contour Rows | Points Sum | Max Points | Comment |
| --- | --- | ---: | ---: | ---: | --- |
| `cap002` | one full `1280x720` ROI | 39 | 2,293 | 106 | tag-sized contours after huge scan |
| `cap021` | one full `1280x720` ROI | 30 | 1,927 | 96 | tag-sized contours after huge scan |
| `cap010` | one `920x720` ROI | 33 | 3,299 | 127 | tag-sized contours after large scan |
| `j3` | two `704x960` ROIs | 39 | 2,485 | 189 | useful contours split over two huge halves |
| `j4` | 31 fragment ROIs | 31 | 6,065 | 294 | many-fragment class, different from full-sheet cases |

Interpretation:

- For full-sheet cases, the final useful contour set is small and tag-sized.
- The cost comes from locating/tracing these contours across very large weak
  masks, not from decoding them.
- A viable replacement should generate tag-sized contour boxes or refined quads
  directly from compact/run evidence, without raster-following the entire sheet.
- `j4` is a separate many-fragment class; it needs bounded per-fragment work and
  ranking, not full-sheet cropping.

## Slow-Still Class Split

The slow stills are not one failure mode.

| Label | ROI-only IDs | Full weak-trace IDs | IDs added by full trace | Bounded component result | Interpretation |
| --- | ---: | ---: | ---: | ---: | --- |
| `j4` | 2 | 30 | 28 | perimeter-multi gets 30 in `8.824 ms` | weak mask already split into tag-like fragments |
| `cap010` | 13 | 29 | 16 | perimeter-multi gets 29 in `9.360 ms` | partial tag-sized component signal exists |
| `cap021` | 12 | 29 | 17 | perimeter-multi gets 28 in `6.951 ms` | partial tag-sized component signal exists |
| `cap016` | 1 | 14 | 13 | perimeter-multi gets 14 in `4.868 ms` | bounded path is enough for this class |
| `c3` | 2 | 19 | 17 | perimeter-multi gets 19 in `5.303 ms` | bounded path is enough for this class |
| `j3` | 2 | 30 | 28 | perimeter-multi gets 2 in `6.414 ms` | giant/full-sheet component; no split signal |
| `cap001` | 3 | 29 | 26 | perimeter-multi gets 9 in `6.014 ms` | giant/full-sheet component; weak split signal |
| `cap002` | 6 | 29 | 23 | perimeter-multi gets 5 in `5.499 ms` | giant/full-sheet component; geometry from bbox is wrong |
| `m1/m2/m5` | 9 | 30 | 21 | perimeter-multi gets 19/22/19 in about `4.7-4.9 ms` | partial split signal, still below quality |

This explains the apparent regression/flip-flop:

- replacing full trace with component/perimeter wins on `j4`, `c3`, `cap016`,
  and nearly wins on `cap010/cap021`;
- the same replacement fails the worst full-sheet masks (`j3`, `cap001`,
  `cap002`) because those masks collapse many tags into one large component;
- full weak trace is robust because it walks the full mask and finds the small
  real contours inside that sheet, but that is exactly why the tail is high.

## Component Candidate Sweep

Output:

`/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v113_component_candidate_modes_slow_stills_20260604_codex`

Best bounded component mode:

| Mode | Avg | Max | Correct IDs / Expected | Notes |
| --- | ---: | ---: | ---: | --- |
| `perimeter_multi_skip1` | `6.145 ms` | `9.360 ms` | `196 / 266` | useful for fragmented/tag-sized masks, fails full-sheet masks |
| `perimeter_skip1` | `5.525 ms` | `8.421 ms` | `147 / 266` | faster but lower quality |

Debug evidence:

- `j4`: weak premerge components are mostly tag-sized; perimeter-multi emits
  enough usable quads and recovers all 30.
- `cap002`: component pass emits many quads from small rectangles, but final
  detections stay at `16;22;26;27;28`; the generated geometry does not match
  actual tag corners.
- `j3`: there is a giant full-frame component plus a few bottom components;
  perimeter-multi only redetects bottom tags `26;27`.

Conclusion: existing component candidates are a partial replacement, not the
replacement. They need a splitter/corner extractor for giant sheet components.

## Projected Component Trace Sweep

Output:

`/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v113_component_project_trace_modes_slow_stills_20260604_codex`

Representative result:

| Mode | Avg | Max | Correct IDs / Expected | Notes |
| --- | ---: | ---: | ---: | --- |
| `proj_trace_150` | `9.250 ms` | `16.278 ms` | `200 / 266` | recovers some full-sheet cases but falls back to full trace too often |
| `proj_trace_multi` | `11.230 ms` | `16.508 ms` | `240 / 266` | better quality only because it often still pays full trace |

Conclusion: projected trace keeps the slow mechanism alive. It is closer to the
right geometry than bbox-only quads, but it does not solve max latency.

## Contour Backend Sweep

Output:

`/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v113_contour_algorithm_slow_stills_20260604_codex`

All current backends preserve quality but remain slow:

| Backend | Avg | P50 | Max | Verdict |
| --- | ---: | ---: | ---: | --- |
| `suzuki_external` | `12.803 ms` | `13.062 ms` | `16.504 ms` | baseline-quality, slow |
| `component_external` | `12.902 ms` | `13.261 ms` | `16.386 ms` | no material speed win |
| `link_runs_external` | `13.243 ms` | `14.185 ms` | `18.282 ms` | slower |
| `raster_boundary` | `13.289 ms` | `14.868 ms` | `17.502 ms` | slower |

Conclusion: swapping the contour follower is not enough. The problem is the
large ROI/full-sheet search itself.

## Histogram / CLAHE Status

Prior investigation:

`testing/detector_registry/investigations/histogram_clahe_20260603/README.md`

Useful findings:

- CLAHE-like preprocessing strengthens tag evidence, but also creates many
  components and seam/background false positives.
- Feeding histogram/blackhat/CLAHE-like masks into the current rescue trace path
  makes the tail worse (`20-35 ms` focused stills in the blackhat preflight
  probe).
- Full-frame equalize/minmax as a detector switch is rejected because it breaks
  quality on several cases.
- Raw/histogram tag-window scoring can cover many true tag centers:
  - `j3` top 32 windows cover 23/30 centers.
  - `cap002` top 128 windows cover 30/30 centers.
  - but direct decode from these windows is still weak unless padding is large,
    and large padding increases decode cost.

Conclusion: histogram/CLAHE is an evidence/ranking input, not a replacement
mask. The next useful integration is a bounded local corner extractor/refiner
inside ranked windows, not global preprocessing plus trace.

## Current Working Hypothesis

To reduce still max below `5 ms` without sacrificing quality, weak rescue must
stop scanning full-sheet ROIs. The replacement needs two paths:

1. **Fragmented/tag-sized component path** for `j4`, `c3`, `cap016`,
   `cap010/cap021`:
   - use compact components/perimeter evidence;
   - generate tag-sized candidates;
   - decode/refine locally;
   - skip full trace only when unique-ID quality is proven.

2. **Giant sheet splitter path** for `j3`, `cap001`, `cap002`, `m*`:
   - use row/column/run or tile histogram evidence to locate repeated tag
     windows inside a giant component;
   - run local corner extraction in each bounded window;
   - avoid materializing/tracing the whole sheet mask.

The critical missing primitive is therefore not SIMD on the current trace loop.
It is a cheap tag-window/corner extraction primitive that turns giant dim sheets
into bounded tag candidates before contour tracing.

## Full-Sheet Center-Rank Diagnostic - 2026-06-04

Diagnostic outputs:

- `testing/detector_registry/investigations/histogram_clahe_20260603/sampled_tag_score_decode_fullsheet_20260604_codex.csv`
- `testing/detector_registry/investigations/histogram_clahe_20260603/sampled_tag_score_decode_fullsheet_pad150_20260604_codex.csv`
- `testing/detector_registry/investigations/histogram_clahe_20260603/module_cluster_quad_probe/slow_still_fullsheet_20260604_codex_v1/summary.csv`

Purpose: test whether the giant/full-sheet class can be recovered from cheap
ranked tag centers plus bounded local decode, without using board layout and
without full weak trace.

Important result:

| Label | Top-K | Center Cover | Decode Pad | Matched IDs | Comment |
| --- | ---: | ---: | ---: | ---: | --- |
| `j3` | 64 | 23/30 | `0.85x` | 17/30 | center rank has signal, crop too tight |
| `j3` | 64 | 23/30 | `1.50x` | 27/30 | large pad recovers most of full trace quality |
| `cap001` | 64 | 20/30 | `0.85x` | 7/30 | center rank present, geometry too small |
| `cap001` | 64 | 20/30 | `1.50x` | 27/30 | large pad recovers most of full trace quality |
| `cap002` | 64 | 20/30 | `0.85x` | 16/30 | partial recovery |
| `cap002` | 64 | 20/30 | `1.50x` | 27/30 | large pad recovers most of full trace quality |
| `cap001` | 128 | 25/30 | `1.50x` | 28/30 | close to current full weak trace |
| `cap002` | 128 | 26/30 | `1.50x` | 28/30 | close to current full weak trace |

Oracle crop sanity check:

| Label | True retained boxes + 0.25 pad | Matched IDs |
| --- | ---: | ---: |
| `j3` | 30 crops | 26 |
| `cap001` | 30 crops | 28 |
| `cap002` | 30 crops | 28 |

Interpretation:

- Local decode of dim tags is viable when the box is right.
- The sampled center ranker already places candidates near most true tags.
- The failing piece is side/border localization. Current ranked boxes often hit
  high-contrast internal modules, not the whole tag boundary.
- `cap001` makes this obvious: top candidates frequently contain the true tag
  center but are only about `0.3-0.6x` of the tag width, so normal local decode
  misses. A brute `1.50x` pad recovers IDs but is too expensive as a final
  production operation.
- Equalize/stretch preprocessing on these crops was worse than raw. Raw local
  intensity is the best current decode input for this class.

Rejected from this probe:

- module-cluster quads as currently written. They produce some strict geometric
  overlap (`j3` 8 unique geo IDs, `cap002` 14 unique geo IDs in the focused
  raw run), but exact decode is essentially zero and the diagnostic cost is
  hundreds of milliseconds in Python.
- larger max sampled-window side alone. `cap001` did not improve when the
  candidate side range was widened to `260`; the center score is locking onto
  internal contrast rather than full tag extent.
- existing Rust `--sampled-tag-rois` as a plain ROI source. With v113,
  `--disable-weak-rescue --sampled-tag-rois --sampled-tag-roi-pad-x100 150`
  stayed at only `2` ROI detections on `j3`, `2` on `cap001`, and `4` on
  `cap002` in about `1.2-1.4 ms`. The center signal is useful, but sending the
  padded ROIs into the current mask/quad extraction path does not recover the
  Python crop-decode result.

Next implementation target:

1. Keep the cheap center-rank/window score as an attention stage.
2. Add a bounded side-fit step around each ranked center:
   - scan outward in four directions for quiet-zone-to-dark-border transitions;
   - use integral/row-column sums or sparse local samples so this can map to
     NEON-friendly wide operations;
   - emit a tight square/quad/crop, not a giant padded crop.
3. Direct-decode/refine those fitted local candidates.
4. Measure top-32/top-64 quality and timing against `j3`, `cap001`, `cap002`,
   then only use it to skip full weak trace when unique-ID quality is proven.

## v115 Tile-Seeded ROI Probe - 2026-06-04

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_sampled_direct_grid_diag_20260604_codex_v115`
- sha256: `ccc0f9c559aa4ce981475d06b3aba28ed0b22d370e0ff8651577609a72946bed`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v115_sparse_only_fullsheet_total_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v115_sampled_flags_deep_fullsheet_total_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v115_tile_variant_clean_fullsheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v115_tile_roi_cap_sweep_fullsheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v115_tile_pad_sweep_fullsheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v115_tile_deep_fullsheet_20260604_codex`

Code change for this probe: diagnostic-only direct-grid CSV hook added to the
`--total-only --sparse-mask-rois-only` branch. It does not change accepted
detections. The first focused run accidentally omitted `--total-only`; those
primitive-summary numbers are ignored except for identifying the wrong path.

Baseline without weak rescue:

| Label | Total | Detections | IDs |
| --- | ---: | ---: | --- |
| `j3` | `1.312 ms` | 2 | `26;27` |
| `cap001` | `1.504 ms` | 2 | `17;21` |
| `cap002` | `1.086 ms` | 4 | `22;26;27;28` |

Full sliding sampled-tag ROI source:

| Label | Total | CCL/ROI Select | ROI Quads | Detections |
| --- | ---: | ---: | ---: | ---: |
| `j3` | `89.40 ms` | `82.27 ms` | `6.19 ms` | 22 |
| `cap001` | `67.48 ms` | `60.17 ms` | `6.62 ms` | 15 |
| `cap002` | `65.33 ms` | `59.89 ms` | `4.64 ms` | 26 |

This path proves the signal exists but is unusable as production: it spends
tens of milliseconds in full-frame sampled ROI selection before decode.

Clean tile-seeded variants, weak rescue disabled, `sampled_tag_max_rois=64`,
`sampled_tag_roi_pad_x100=150`:

| Variant | `j3` | `cap001` | `cap002` | Comment |
| --- | ---: | ---: | ---: | --- |
| `tile_direct` | `30 @ 14.070 ms` | `21 @ 11.254 ms` | `27 @ 10.649 ms` | high quality, still too slow |
| `tile_run_bbox` | `30 @ 14.207 ms` | `23 @ 11.675 ms` | `29 @ 10.045 ms` | best quality of this probe |
| `tile_edge_pair` | `28 @ 15.291 ms` | `15 @ 17.569 ms` | `29 @ 15.317 ms` | slower and weaker on `cap001` |
| `tile_score` | `18 @ 12.935 ms` | `14 @ 14.329 ms` | `19 @ 14.005 ms` | not enough quality |
| `tile_run_score` | `29 @ 40.855 ms` | `19 @ 43.993 ms` | `28 @ 39.737 ms` | rejected: too slow |

ROI cap sweep (`12..48`) did not materially reduce time or quality. With cap
`12`, `tile_run_bbox` still returned `30/23/29` detections, so the limiting
factor is not post-cap count; it is proposal geometry/trace area.

Deep timing for cap `12`, pad `150`:

| Variant | Label | Total | CCL/ROI Select | ROI Quads | ROI Count | Trace Area | Max ROI Area |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `tile_direct` | `j3` | `11.06 ms` | `3.60 ms` | `6.44 ms` | 11 | 1,529,776 | 207,936 |
| `tile_direct` | `cap001` | `11.26 ms` | `2.78 ms` | `7.75 ms` | 13 | 1,171,234 | 207,936 |
| `tile_direct` | `cap002` | `9.40 ms` | `2.78 ms` | `5.45 ms` | 12 | 1,120,477 | 207,936 |
| `tile_run_bbox` | `j3` | `12.84 ms` | `6.01 ms` | `5.88 ms` | 5 | 1,152,703 | 380,800 |
| `tile_run_bbox` | `cap001` | `12.99 ms` | `5.53 ms` | `6.34 ms` | 8 | 884,366 | 462,400 |
| `tile_run_bbox` | `cap002` | `9.80 ms` | `5.22 ms` | `3.80 ms` | 10 | 863,140 | 421,600 |

Pad sweep conclusion:

- At pad `0..20`, total can approach `4.6-8.7 ms`, but quality collapses
  (`tile_direct` only `5-7` IDs; `tile_run_bbox` up to `15/4/19`).
- Pad `40..80` is the transition zone. `tile_run_bbox` pad `40` gives
  `22/21/28` in `11.4/12.9/11.3 ms`; `tile_direct` pad `80` gives
  `25/19/28` in `10.5/10.3/12.9 ms`.
- Pad `100..150` gives the best quality but stays around `10-15 ms`.

Current conclusion:

Tile-seeded proposals are the best replacement direction so far because they
recover near weak-trace quality on `j3` and `cap002`, and better than the old
ROI-only path on `cap001`. They are not production-fast yet because they still
feed large padded ROIs into contour trace. The next real speed target is to
replace "large ROI -> materialize mask -> contour trace" with "tile/run seed ->
tight side fit -> direct quad/crop decode". Optimizing the existing trace loop
or adding more Rayon threads will not get max under `5 ms` while trace area is
near one million pixels per still.

## v116 Tile-Seed Direct Decode Rejection - 2026-06-04

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tile_seed_direct_diag_20260604_codex_v116`
- sha256: `d435dd1fb6d11694da4b3961fd1ec2fe4efc0f9393c1aa20a0aef6d3e9062dcf`

Code change for this probe: diagnostic-only `EIDOS_TILE_SEED_DIRECT_DECODE_CSV`
writer. It runs after compact-run mask/ROI selection and before normal ROI
trace. It generates tile-seed candidates with the existing tile-seed proposal
code, then direct-decodes scaled square variants of each candidate ROI. It does
not feed accepted detections into the detector output.

Focused output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v116_tile_seed_direct_decode_fullsheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v116_tile_seed_direct_decode_pad_sweep_20260604_codex`

Main result with `sampled_tag_max_rois=12`, pad `150`:

| Variant | Label | Normal Trace Detections | Direct Decode Time | Direct ROIs | Direct Unique IDs |
| --- | --- | ---: | ---: | ---: | ---: |
| `tile_direct` | `j3` | 30 | `5.339 ms` | 11 | 1 |
| `tile_direct` | `cap001` | 21 | `4.000 ms` | 11 | 1 |
| `tile_direct` | `cap002` | 27 | `3.507 ms` | 6 | 0 |
| `tile_run_bbox` | `j3` | 30 | `6.069 ms` | 4 | 0 |
| `tile_run_bbox` | `cap001` | 23 | `6.149 ms` | 6 | 0 |
| `tile_run_bbox` | `cap002` | 29 | `5.528 ms` | 6 | 1 |

Pad sweep on `tile_direct` (`0,40,80,100,125,150`) did not fix this. Direct
axis-aligned square decode mostly found `0-2` unique IDs while the same
candidates, when routed through normal ROI trace, found `14-30` IDs depending
on pad.

Interpretation:

- The tile-seed candidate cost is bounded, but axis-aligned square decode is not
  the missing replacement.
- The normal trace path is doing necessary local corner/quad work, not merely
  finding the right crop.
- The next viable replacement is therefore a bounded local quad extractor inside
  each tile seed: use the tile/run candidate as an attention window, but fit
  actual edges/corners locally before decode.
- This should still avoid the current pathological full-sheet trace area, but
  it cannot skip corner extraction entirely.

## v117 Run-BBox Side/Pad Sweep - 2026-06-04

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_run_bbox_side_diag_20260604_codex_v117`
- sha256: `5670b6d3683478ea7816a371676e290c7164a1c5d266ac943624ab258dc48011`

Code change for this probe: env-only diagnostic override
`EIDOS_SAMPLED_TAG_RUN_BBOX_SIDE_X100`. Default remains `150`, so normal behavior
is unchanged unless the env var is set.

Focused output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v117_run_bbox_side_pad_sweep_fullsheet_20260604_codex`

Sweep:

- side multiplier: `90,100,110,120,130,140,150`
- pad: `0,20,40,60,80`
- stills: `j3`, `cap001`, `cap002`
- weak rescue disabled
- tile-run-bbox proposals with real ROI trace/decode

Result shape:

| Regime | Example | Time | Quality |
| --- | --- | ---: | ---: |
| near budget | side `90`, pad `0`, `cap002` | `4.629 ms` | 4 IDs |
| low latency but weak | side `90`, pad `40`, `j3/cap001/cap002` | `5.9-7.2 ms` | `10/3/9` IDs |
| transition | side `110`, pad `60`, `j3/cap001/cap002` | `9.57-10.28 ms` | `19/16/26` IDs |
| high quality | side `110`, pad `80`, `j3/cap001/cap002` | `12.26-12.75 ms` | `29/21/29` IDs |
| high quality | side `150`, pad `40`, `j3/cap001/cap002` | `10.54-13.10 ms` | `22/21/28` IDs |
| best cap001 in sweep | side `150`, pad `80`, `cap001` | `15.039 ms` | 24 IDs |

Conclusion:

Simple run-bbox side/pad tuning cannot satisfy both constraints. Tight boxes
bring timing closer to the budget but lose most tags. Large boxes recover tags
but reintroduce high trace cost. This reinforces the current target: keep the
tile/run seed as attention, then perform a bounded local quad/corner extraction
inside the window rather than tracing the whole padded ROI or direct-decoding an
axis-aligned square.

## v119 Directional Quad Refinement Rejection - 2026-06-04

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tile_seed_directional_refine_diag_20260604_codex_v119`
- sha256: `f0095e3e48a13d6b37328806220ee65c436b3064f040879fb43d0bda3e4a9c40`

Focused output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v119_tile_seed_directional_refine_fullsheet_20260604_codex`

The v118 directional line-fit probe produced many near decodes (`hamming <= 2`)
but no exact decodes. v119 attempted to refine those near candidates by using
the near-decoded bit grid as a scoring target, then direct-decoding the refined
quad.

| Variant | Label | Total | Trace Detections | Diag Time | Refine Time | Seed ROIs | Generated | Scored | Near Unique | Refined Unique |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `tile_direct` | `j3` | `39.595 ms` | 25 | `28.089 ms` | `4.359 ms` | 12 | 288 | 275 | 20 | 0 |
| `tile_direct` | `cap001` | `36.559 ms` | 19 | `25.268 ms` | `4.435 ms` | 12 | 288 | 270 | 20 | 0 |
| `tile_direct` | `cap002` | `34.874 ms` | 28 | `24.473 ms` | `5.454 ms` | 12 | 288 | 271 | 21 | 0 |
| `tile_run_bbox` | `j3` | `44.886 ms` | 29 | `29.746 ms` | `2.555 ms` | 11 | 264 | 240 | 14 | 0 |
| `tile_run_bbox` | `cap001` | `42.775 ms` | 24 | `27.175 ms` | `4.764 ms` | 11 | 264 | 239 | 19 | 0 |
| `tile_run_bbox` | `cap002` | `39.190 ms` | 27 | `27.270 ms` | `3.606 ms` | 7 | 168 | 151 | 18 | 0 |

Conclusion:

- The tile-seed attention signal is real: the candidates contain many IDs close
  enough to near-decode.
- The local directional line-fit geometry is not accurate enough for exact
  decoding, and grid-score refinement did not close the gap.
- This path is rejected as implemented. The next local replacement needs a real
  corner/topology extractor from the local binary structure, not a decoder retry
  loop over weakly fit directional quads.

## Slow Still Deep Timing: Luma-Patch Rescue Regression - 2026-06-04

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tile_seed_directional_refine_diag_20260604_codex_v119`
- sha256: `f0095e3e48a13d6b37328806220ee65c436b3064f040879fb43d0bda3e4a9c40`

Focused output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/slow_still_deep_v119_luma_patch_20260604_codex`

Args:

- `--profile cm5-universal-3000`
- `--roi-quad-workers 4 --roi-quads-parallel-lpt`
- `--weak-rescue-luma-tile-patch-local-trace-rois`
- `--weak-rescue-luma-tile-patch-local-trace-max-rois 12`
- `--weak-rescue-luma-tile-patch-local-trace-seed-limit 256`
- `--weak-rescue-luma-tile-patch-local-trace-pad 40`
- `--weak-rescue-luma-tile-patch-local-trace-min-score-x1000 0`
- `--weak-rescue-pretrace-candidate-skip-full-min-detections 999`
- `--total-deep-stage-timing`
- `RAYON_NUM_THREADS=4`

| Label | Total | Weak Rescue | Trigger | Trace ROIs | Trace Area | Max ROI Area | Weak Trace | Weak Decode | Added | Final Detections |
| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `j4` | `41.775 ms` | `39.69 ms` | `many_fragment` | 42 | 414,471 | 21,756 | `4.42 ms` | `258.89 us` | 44 | 30 |
| `j3` | `37.566 ms` | `36.15 ms` | `bright_board_cluster` | 2 | 1,351,680 | 675,840 | `6.24 ms` | `139.31 us` | 36 | 30 |
| `cap001` | `33.271 ms` | `31.84 ms` | `close_or_dim_cluster` | 2 | 1,013,760 | 506,880 | `4.77 ms` | `163.98 us` | 42 | 30 |
| `c3` | `30.148 ms` | `29.03 ms` | `sparse_tile_roi_sheet` | 2 | 1,013,760 | 506,880 | `4.87 ms` | `139.39 us` | 28 | 19 |
| `cap002` | `29.117 ms` | `27.98 ms` | `tile_roi_sheet` | 1 | 921,600 | 921,600 | `4.95 ms` | `158.98 us` | 31 | 29 |
| `cap016` | `27.886 ms` | `26.81 ms` | `sparse_tile_roi_sheet` | 2 | 630,732 | 627,120 | `3.96 ms` | `92.98 us` | 21 | 14 |
| `cap021` | `26.320 ms` | `25.24 ms` | `tile_roi_sheet` | 1 | 921,600 | 921,600 | `5.30 ms` | `171.54 us` | 17 | 29 |
| `cap010` | `24.695 ms` | `22.80 ms` | `tile_roi_sheet` | 1 | 662,400 | 662,400 | `3.65 ms` | `180.00 us` | 16 | 30 |
| `m5` | `19.168 ms` | `18.44 ms` | `tile_roi_sheet` | 1 | 307,200 | 307,200 | `7.35 ms` | `226.76 us` | 21 | 29 |
| `m1` | `17.005 ms` | `16.33 ms` | `tile_roi_sheet` | 1 | 307,200 | 307,200 | `2.32 ms` | `131.79 us` | 21 | 29 |
| `m2` | `16.363 ms` | `15.23 ms` | `tile_roi_sheet` | 1 | 307,200 | 307,200 | `2.34 ms` | `133.96 us` | 21 | 29 |

Normal-path timing on these same stills is not the problem. Mask prep,
CCL/ROI selection, and normal ROI quad extraction are generally below `2 ms`
combined. Decode is also cheap. The slow tail is weak rescue: mostly huge trace
ROIs, plus substantial rescue control overhead around the trace.

Implication:

- This luma-patch rescue shape is not production viable.
- SIMD work should target the new bounded local extraction primitive, not the
  current full-sheet rescue trace. Optimizing a path that traces `0.3M-1.35M`
  pixels per still cannot reliably hit a sub-`5 ms` max.
- Preprocessing experiments such as histogram equalization or CLAHE must be
  judged by whether they reduce trace ROI area while preserving IDs. A nicer
  mask that still routes to full-sheet trace does not solve the tail.

## Bounded Rescue / Preprocess Sweep - 2026-06-04

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tile_seed_directional_refine_diag_20260604_codex_v119`
- sha256: `f0095e3e48a13d6b37328806220ee65c436b3064f040879fb43d0bda3e4a9c40`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/slow_still_bounded_preprocess_sweep_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/slow_still_area_cap_component_hybrid_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_seed_direct_grid_offset_probe_20260604_codex`

### Budgeted Full Trace

Tested existing weak rescue with trace budgets (`3 ms` and `5 ms`) over
`160x120` ranked tiles.

Representative results:

| Variant | Worst Total | Quality Shape | Verdict |
| --- | ---: | --- | --- |
| `budget3_geom` | `72.359 ms` (`j3`) | `j3` 7, `cap001` 14, `cap002` 22 | reject: slower and weaker |
| `budget5_geom` | `74.360 ms` (`j3`) | `j3` 7, `cap001` 15, `cap002` 24 | reject: slower and weaker |
| `budget5_fg` | `47.374 ms` (`j3`) | `j3` 7, `cap001` 15, `cap002` 24 | reject: still far too slow |

Conclusion: tile-budgeting the existing trace is not a viable latency cap. It
adds ranking/splitting overhead and still fails the giant-sheet quality target.

### Low-Res Blackhat ROI Source

Weak rescue disabled. Low-res blackhat was used only as a bounded ROI source.

| Variant | Full-Res Time Shape | 640x480 Time Shape | Quality Shape | Verdict |
| --- | ---: | ---: | --- | --- |
| `lowblackhat_fast` | `7.4-10.9 ms` | `3.8-3.9 ms` | `j3` 17, `cap001` 10, `cap002` 14, `cap021` 19 | bounded-ish, not enough quality |
| `lowblackhat_more` | `7.8-11.0 ms` | `4.4-5.4 ms` | `j3` 17, `cap001` 12, `cap002` 15, `cap021` 20 | marginal quality gain, slower |

Conclusion: blackhat has usable evidence but is not a detector replacement. It
is another attention/ranking input unless paired with a better local
corner/side fit.

### Component Perimeter With Giant Trace Area Cap

This test enabled perimeter component candidates and capped full weak trace
ROIs so giant sheets are dropped instead of traced.

| Variant | Label | Total | Detections | Comment |
| --- | --- | ---: | ---: | --- |
| `perim_cap150` | `j4` | `8.585 ms` | 30 | fragmented case solved, over budget |
| `perim_cap150` | `c3` | `5.375 ms` | 19 | near budget and correct count |
| `perim_cap150` | `cap016` | `4.442 ms` | 14 | bounded path works |
| `perim_cap150` | `j3` | `6.217 ms` | 2 | giant sheet unsolved |
| `perim_cap150` | `cap001` | `4.826 ms` | 9 | giant sheet unsolved |
| `perim_cap150` | `cap002` | `4.272 ms` | 5 | giant sheet unsolved |
| `perim_cap150` | `cap010` | `4.918 ms` | 13 | partial component signal only |
| `perim_cap150` | `cap021` | `4.561 ms` | 12 | partial component signal only |

Adding low-res blackhat to this hybrid worsened time (`j4` `19.075 ms`,
`cap001` `16.796 ms`) and did not solve the giant-sheet class.

Conclusion: area-capped component rescue cleanly separates the classes. It is a
reasonable bounded fragment/tag-sized path, but it cannot replace full trace for
giant sheets.

### Tile-Seed Center Grid Offset

Weak rescue disabled. Tested whether expanding each tile seed to nearby center
offsets fixes the giant-sheet misses.

| Pad | `j3` | `cap001` | `cap002` | Verdict |
| ---: | --- | --- | --- | --- |
| `0` | `2 @ 5.294 ms` | `2 @ 4.858 ms` | `4 @ 4.383 ms` | no improvement |
| `20` | `3 @ 5.171 ms` | `3 @ 5.176 ms` | `4 @ 5.631 ms` | tiny quality gain |
| `40` | `4 @ 5.787 ms` | `3 @ 6.949 ms` | `6 @ 5.924 ms` | still far short |
| `80` | `5 @ 9.782 ms` | `5 @ 10.789 ms` | `10 @ 7.483 ms` | slower, still weak |

Conclusion: the misses are not just center-offset mistakes. Increasing center
coverage and pad helps only slightly. The missing piece remains local side and
corner localization.

## v120/v121 Projection-Fit Side Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_CSV`
- production detections unchanged unless the env var is set

v120 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_fit_diag_20260604_codex_v120`
- sha256: `068079ad709cbc3efb057976f0e2a642f1da57b728e7513e18c7ff04d3669c86`

v121 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_fit_offset_diag_20260604_codex_v121`
- sha256: `e4a1b33edb222d5b8d2d26dd2b6b4e692b4fca9b85de221ff3840a10d8e6f6a4`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v120_projection_fit_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v121_projection_fit_offset_giant_sheet_20260604_codex`

Purpose:

Test a bounded side-fit primitive for giant-sheet stills. It starts from tile
seed ROIs, uses compact-run row/column projections inside each seed window to
fit a square, then direct-grid-decodes the fitted square. v121 additionally
tries small center offsets around each fitted square.

v120 result shape:

| Variant | Label | Diag Time | Generated | Exact Unique | Near Unique | Refined Unique |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `pad0` | `j3` | `6.662 ms` | 22 | 0 | 5 | 0 |
| `pad0` | `cap001` | `6.917 ms` | 19 | 0 | 12 | 0 |
| `pad0` | `cap002` | `6.196 ms` | 20 | 0 | 9 | 0 |
| `pad40` | `j3` | `6.499 ms` | 18 | 0 | 8 | 1 |
| `pad40` | `cap001` | `7.072 ms` | 20 | 0 | 11 | 0 |
| `pad40` | `cap002` | `5.131 ms` | 14 | 0 | 8 | 0 |
| `pad80` | `j3` | `5.705 ms` | 14 | 0 | 8 | 0 |
| `pad80` | `cap001` | `5.610 ms` | 12 | 0 | 7 | 0 |
| `pad80` | `cap002` | `5.177 ms` | 11 | 0 | 8 | 0 |

v121 offset result shape:

| Variant | Label | Diag Time | Generated | Exact Unique | Near Unique | Refined Unique |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `pad0` | `j3` | `44.029 ms` | 256 | 1 | 29 | 3 |
| `pad0` | `cap001` | `51.323 ms` | 256 | 1 | 24 | 3 |
| `pad0` | `cap002` | `44.229 ms` | 256 | 0 | 25 | 0 |
| `pad40` | `j3` | `42.224 ms` | 256 | 1 | 25 | 4 |
| `pad40` | `cap001` | `45.885 ms` | 256 | 3 | 29 | 3 |
| `pad40` | `cap002` | `44.990 ms` | 252 | 0 | 29 | 1 |
| `pad80` | `j3` | `44.099 ms` | 252 | 3 | 26 | 2 |
| `pad80` | `cap001` | `39.159 ms` | 207 | 1 | 26 | 4 |
| `pad80` | `cap002` | `36.611 ms` | 195 | 1 | 25 | 2 |

Interpretation:

- Projection-fit windows contain real payload information: v121 near-decodes
  most IDs on the giant-sheet cases.
- Exact decode and grid-score refinement remain sparse, so square projection
  fitting is not accurate enough as a final corner model.
- Brute center offsets convert the signal into latency instead of exact
  detections. The diagnostic spends `36-51 ms` mostly in direct decode over too
  many square variants.

Conclusion:

Projection side fitting is rejected as the final primitive. It is useful
evidence that the ranked windows are close to the correct tags, but the next
step must extract actual local corners/topology from each window. More square
offset/scale decode variants will keep reproducing the same speed/quality
tradeoff.

## v122 Wide Grid-Score Refinement Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_CSV`
- `EIDOS_TILE_SEED_PROJECTION_FIT_WIDE_REFINE=1`
- production detections unchanged unless the env vars are set

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_fit_wide_refine_diag_20260604_codex_v122`
- sha256: `54c24e9ff5039028f27fe17d4cd6bfb8bcd4f2a9fd32f40ab6635b12bbcf8f53`

Focused output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v122_projection_fit_wide_refine_giant_sheet_20260604_codex`

Purpose:

Test whether the near-decoded projection windows from v120/v121 can be made
exact by a wider grid-score optimizer. The optimizer searches broader scale,
translation, and corner perturbations, but only inside the diagnostic path.

Run settings:

- `EIDOS_TILE_SEED_PROJECTION_FIT_EMIT_LIMIT=96`
- `EIDOS_TILE_SEED_PROJECTION_FIT_WIDE_TRANSLATE=12`
- `EIDOS_TILE_SEED_PROJECTION_FIT_WIDE_CENTER_DIST=28`

Result:

| Variant | Label | Diag Time | Generated | Exact Unique | Near Unique | Refined Unique |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `pad40` | `j3` | `40.536 ms` | 96 | 0 | 21 | 1 |
| `pad40` | `cap001` | `47.134 ms` | 96 | 1 | 17 | 4 |
| `pad40` | `cap002` | `40.086 ms` | 96 | 0 | 22 | 2 |
| `pad80` | `j3` | `37.891 ms` | 96 | 1 | 22 | 3 |
| `pad80` | `cap001` | `43.871 ms` | 96 | 0 | 20 | 8 |
| `pad80` | `cap002` | `39.313 ms` | 96 | 0 | 19 | 5 |

Conclusion:

Wide grid-score refinement is rejected for the giant-sheet corner primitive.
It confirms the same pattern as v121: many near IDs are present, but the
optimizer cannot convert them into enough exact IDs, and the cost is tens of
ms.

## v113 Slow-Still Rerun - 2026-06-04

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diffid_dedup_profile_neon_20260604_codex_v113`
- sha256: `f612eebf0e10dc1fb8d1db663f231fe67e20c60158efd34847b2de2ec3f2e613`

Run:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v113_rerun_slow_still_analysis_20260604_codex`
- `--profile cm5-universal-3000`
- `--roi-quad-workers 4 --roi-quads-parallel-lpt`
- `RAYON_NUM_THREADS=4`
- slow-still manifest: `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest_tail_focus_v93_20260604_codex.csv`

Fresh gate result:

| Scope | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| combined | `1.424 ms` | `1.083 ms` | `2.304 ms` | `16.240 ms` |
| robot | `1.380 ms` | `1.083 ms` | `2.213 ms` | `13.734 ms` |
| stills | `9.703 ms` | `9.389 ms` | `16.240 ms` | `16.240 ms` |

Quality:

- robot detections: `3018`
- stills: `10 OK / 1 LOW`
- only still failure: `cap002`, missing explicit ID `0`

Slowest still totals from the gate:

| Label | Total | Status | Notes |
| --- | ---: | --- | --- |
| `cap002` | `16.240 ms` | LOW | misses ID `0` |
| `j3` | `13.311 ms` | OK | full board recovered |
| `j4` | `12.597 ms` | OK | full board recovered |
| `cap021` | `10.815 ms` | OK | full board recovered |
| `cap010` | `9.605 ms` | OK | full board recovered |
| `cap001` | `9.389 ms` | OK | full board recovered |
| `c3` | `9.119 ms` | OK | expected partial board |

Deep per-still attribution is stable even though single-shot deep timings vary
from the gate totals. Normal-path work remains small; the tail lives in weak
rescue.

| Label | Deep Total | Weak Rescue | Weak Trace | Weak Mask | Weak ROI-Only | Weak Decode | Trace ROIs | Trace Area | Max ROI Area | Trigger |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `j3` | `16.611 ms` | `14.707 ms` | `9.330 ms` | `3.508 ms` | `0.528 ms` | `0.107 ms` | 2 | 1,351,680 | 675,840 | bright_board_cluster |
| `cap001` | `11.899 ms` | `10.149 ms` | `5.311 ms` | `2.943 ms` | `0.942 ms` | `0.116 ms` | 2 | 1,013,760 | 506,880 | close_or_dim_cluster |
| `cap002` | `10.868 ms` | `9.715 ms` | `6.128 ms` | `1.547 ms` | `0.853 ms` | `0.108 ms` | 1 | 921,600 | 921,600 | tile_roi_sheet |
| `cap021` | `10.623 ms` | `9.497 ms` | `5.456 ms` | `1.571 ms` | `1.477 ms` | `0.106 ms` | 1 | 921,600 | 921,600 | tile_roi_sheet |
| `j4` | `11.817 ms` | `9.777 ms` | `3.725 ms` | `1.319 ms` | `2.602 ms` | `0.170 ms` | 42 | 414,471 | 21,756 | many_fragment |
| `cap010` | `9.686 ms` | `7.918 ms` | `3.603 ms` | `1.495 ms` | `1.854 ms` | `0.113 ms` | 1 | 662,400 | 662,400 | tile_roi_sheet |
| `c3` | `8.428 ms` | `7.393 ms` | `4.154 ms` | `1.586 ms` | `0.894 ms` | `0.085 ms` | 2 | 1,013,760 | 506,880 | sparse_tile_roi_sheet |

Interpretation:

- `cap002`, `cap021`, `cap010`, `j3`, `cap001`, and `c3` are giant-sheet
  cases. Weak rescue traces one or two enormous ROIs (`0.63M-1.35M` pixels).
- `j4` is the fragmented case. It has many small ROIs, not one giant ROI, but
  still pays weak-rescue control and ROI-only overhead.
- Decode is not the issue: weak-rescue decode is about `0.085-0.170 ms`.
- The normal path is not the issue: mask/CCL/normal ROI quads are usually below
  `1.8 ms` combined even on the slow stills.
- The max problem cannot be fixed by minor SIMD tuning of decode or ordinary
  ROI selection. The production path needs to avoid broad weak trace for giant
  sheets and replace it with bounded local tag-window/corner extraction.

## v123 Tile-Seed Local Quad Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_LOCAL_QUAD_CSV`
- production detections unchanged unless the env var is set

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tile_seed_local_quad_diag_20260604_codex_v123`
- sha256: `4b0b421302bc6a0231ecd56b974a30aa29358e245f8d59c668c335b95dff5789`

Purpose:

Test whether the near-decoded tile/projection windows from v120 can be converted
into exact detections by real local mask plus contour/quad extraction, instead
of more square direct-decode variants.

Implementation shape:

- use existing tile-seed ROIs;
- use the v120 projection-fit window generator to get tag-sized windows;
- materialize only each small local compact-run mask;
- run `CandidateQuadFinder` on the local mask;
- direct-grid decode the extracted real quads.

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v123_tile_seed_local_quad_tile_direct_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v123_tile_seed_local_quad_topn_sweep_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v123_tile_seed_local_quad_run_bbox_giant_sheet_20260604_codex`

### Wrong Seed Variant Check

First run used `--sampled-tag-tile-seed-run-score-rois`. That was the wrong
comparison to v120: it produced `0` seed ROIs on `j3`, `cap001`, and `cap002`,
while still spending about `38-40 ms` in the diagnostic seed scan. Rejected as
a setup error, not a primitive result.

### Tile-Direct Local Quad Result

Args included:

- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- `--sampled-tag-max-rois 64`
- `--sampled-tag-max-tile-seeds 192`
- `--sampled-tag-min-side 44`
- `--sampled-tag-max-side 180`
- `--sampled-tag-roi-pad-x100 40/80`
- `EIDOS_TILE_SEED_LOCAL_QUAD_WINDOW_LIMIT=96`

| Variant | Label | Diagnostic Time | Local Quad Time | Decode Time | Windows | Quads | Exact Unique | Near Unique |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `pad40` | `j3` | `24.406 ms` | `11.743 ms` | `3.616 ms` | 96 | 109 | 0 | 1 |
| `pad40` | `cap001` | `17.748 ms` | `13.015 ms` | `0.398 ms` | 96 | 19 | 1 | 1 |
| `pad40` | `cap002` | `15.941 ms` | `11.477 ms` | `0 ms` | 96 | 0 | 0 | 0 |
| `pad80` | `j3` | `18.809 ms` | `11.676 ms` | `2.173 ms` | 96 | 93 | 0 | 1 |
| `pad80` | `cap001` | `17.575 ms` | `12.810 ms` | `0.405 ms` | 96 | 20 | 1 | 1 |
| `pad80` | `cap002` | `16.560 ms` | `12.546 ms` | `0 ms` | 96 | 0 | 0 | 0 |

Top-N sweep, `pad40`:

| Window Limit | Label | Diagnostic Time | Local Quad Time | Windows | Quads | Exact Unique | Near Unique |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 12 | `j3` | `5.804 ms` | `1.474 ms` | 12 | 15 | 0 | 1 |
| 12 | `cap001` | `4.389 ms` | `1.765 ms` | 12 | 0 | 0 | 0 |
| 12 | `cap002` | `4.041 ms` | `1.428 ms` | 12 | 0 | 0 | 0 |
| 24 | `j3` | `8.377 ms` | `3.001 ms` | 24 | 29 | 0 | 1 |
| 24 | `cap001` | `6.276 ms` | `3.298 ms` | 24 | 4 | 1 | 1 |
| 24 | `cap002` | `5.834 ms` | `2.998 ms` | 24 | 0 | 0 | 0 |
| 48 | `j3` | `12.318 ms` | `6.018 ms` | 48 | 56 | 0 | 1 |
| 48 | `cap001` | `9.992 ms` | `6.583 ms` | 48 | 7 | 1 | 1 |
| 48 | `cap002` | `9.142 ms` | `5.760 ms` | 48 | 0 | 0 | 0 |

### Tile-Run-BBox Local Quad Result

Alternate seed source, `pad40`, 48 windows:

| Label | Diagnostic Time | Local Quad Time | Decode Time | Windows | Quads | Exact Unique | Near Unique |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `j3` | `15.589 ms` | `5.700 ms` | `2.137 ms` | 48 | 55 | 0 | 1 |
| `cap001` | `10.351 ms` | `6.576 ms` | `0.275 ms` | 48 | 11 | 1 | 1 |
| `cap002` | `9.449 ms` | `6.008 ms` | `0.125 ms` | 48 | 10 | 0 | 0 |

Conclusion:

Tile-seed local contour extraction is rejected as a giant-sheet replacement in
this form. It is real corner extraction, but it fails both constraints:

- quality is far short (`0-1` exact unique IDs on the giant-sheet cases);
- cost still grows linearly with window count and exceeds the `5 ms` max target
  before recovering enough IDs.

Interpretation:

- The v120/v121 near-ID signal came from square direct-decode windows that were
  close to tag payloads, not from clean local binary contours.
- The compact-run local masks inside these windows often do not isolate a tag
  contour at all (`cap002` produced zero quads in the tile-direct run), or
  produce quads that still decode only near/wrong.
- The next primitive should not be "run the normal contour finder in many
  small windows." It needs a cheaper, tag-specific corner objective inside a
  bounded window: border/quiet-zone edge alignment, side transition fitting, or
  payload-grid-consistent corner fitting from local image gradients.

## v124 Projection Refine Mode Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_CSV`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE`
- `EIDOS_TILE_SEED_PROJECTION_FIT_EDGE_SEARCH`
- production detections unchanged unless the env vars are set

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_refine_modes_diag_20260604_codex_v124`
- sha256: `f67b3b6555bbd6b2cf9cc36cfd580735beb021e02dd7532b0ca7b6b3adbcb81e`

Focused output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v124_projection_refine_modes_giant_sheet_20260604_codex`

Purpose:

Reuse the v120 projection windows and try existing tag-specific refiners on
near-decoded windows: `grid`, `side_offset`, `edges`, `side_offset+grid`,
`edges+grid`, `relaxed+grid`, and `corners+grid`.

Args included:

- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- `--sampled-tag-max-rois 64`
- `--sampled-tag-max-tile-seeds 192`
- `--sampled-tag-min-side 44`
- `--sampled-tag-max-side 180`
- `--sampled-tag-roi-pad-x100 40`
- `EIDOS_TILE_SEED_PROJECTION_FIT_SEED_LIMIT=24`
- `EIDOS_TILE_SEED_PROJECTION_FIT_EMIT_LIMIT=96`
- `EIDOS_TILE_SEED_PROJECTION_FIT_EDGE_SEARCH=16`
- `EIDOS_TILE_SEED_PROJECTION_FIT_EDGE_CLOSEST_STRONG=1`

Result:

| Mode | Label | Diagnostic Time | Near Unique | Refined Unique | Refined IDs |
| --- | --- | ---: | ---: | ---: | --- |
| `grid` | `j3` | `17.777 ms` | 23 | 0 | - |
| `grid` | `cap001` | `20.061 ms` | 17 | 2 | `25;5` |
| `grid` | `cap002` | `18.813 ms` | 22 | 2 | `14;24` |
| `side_offset` | `j3` | `9.115 ms` | 23 | 0 | - |
| `side_offset` | `cap001` | `8.529 ms` | 17 | 0 | - |
| `side_offset` | `cap002` | `9.152 ms` | 22 | 0 | - |
| `edges` | `j3` | `16.386 ms` | 23 | 0 | - |
| `edges` | `cap001` | `17.568 ms` | 17 | 1 | `21` |
| `edges` | `cap002` | `14.852 ms` | 22 | 0 | - |
| `side_offset+grid` | `j3` | `19.538 ms` | 23 | 0 | - |
| `side_offset+grid` | `cap001` | `21.713 ms` | 17 | 2 | `25;5` |
| `side_offset+grid` | `cap002` | `22.192 ms` | 22 | 2 | `14;24` |
| `edges+grid` | `j3` | `25.477 ms` | 23 | 0 | - |
| `edges+grid` | `cap001` | `29.093 ms` | 17 | 1 | `21` |
| `edges+grid` | `cap002` | `25.820 ms` | 22 | 1 | `14` |
| `relaxed+grid` | `j3` | `23.885 ms` | 23 | 0 | - |
| `relaxed+grid` | `cap001` | `23.463 ms` | 17 | 1 | `5` |
| `relaxed+grid` | `cap002` | `21.663 ms` | 22 | 0 | - |
| `corners+grid` | `j3` | `44.155 ms` | 23 | 1 | `29` |
| `corners+grid` | `cap001` | `54.465 ms` | 17 | 0 | - |
| `corners+grid` | `cap002` | `47.432 ms` | 22 | 0 | - |

Conclusion:

Existing edge/side/grid refiners are rejected as the giant-sheet replacement.
They confirm the key fact but do not solve it:

- the projection windows contain a lot of payload signal (`17-23` near IDs);
- side/edge refiners are cheaper than grid search but do not convert near IDs
  into exact detections;
- grid/corner refinement is too expensive (`18-54 ms`) and still only converts
  `0-2` IDs.

Interpretation:

The first failing stage for the giant-sheet class is now narrowed to **bad
corners / bad sampling geometry after a useful tag-sized window exists**, not
no evidence and not no ROI. The next diagnostic should optimize the objective
the decoder actually cares about: hamming distance and bit-margin stability for
the near-decoded ID/rotation, rather than generic luminance separation or local
contour/edge fit.

## v125 Hamming-Margin Projection Refine Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=hamming_margin`
- production detections unchanged unless the env vars are set

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_hamming_margin_diag_20260604_codex_v125`
- sha256: `922214d9581a222f38085b8efb6adf85559001f0eb8ab151c56a13af82c0418c`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v125_hamming_margin_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v125_hamming_margin_topn_giant_sheet_20260604_codex`

Purpose:

Test whether the v120/v124 near-decoded projection windows can be converted by
optimizing the decoder-shaped objective directly: payload hamming mismatch
against the near ID/rotation plus bit-margin stability. This avoids contour
work, but still performs bounded scale/translate/corner search inside each
candidate window.

Full 96-window check:

| Label | Diagnostic Time | Decode/Refine Time | Near Unique | Refined Unique | Refined IDs |
| --- | ---: | ---: | ---: | ---: | --- |
| `j3` | `47.575 ms` | `44.194 ms` | 23 | 7 | `24;...` |

Top-N bounded sweep:

| Variant | Label | Diagnostic Time | Decode/Refine Time | Windows | Near Unique | Refined Unique | Refined IDs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `emit12_i2` | `j3` | `8.554 ms` | `5.323 ms` | 12 | 6 | 1 | `24` |
| `emit12_i2` | `cap001` | `8.506 ms` | `6.036 ms` | 12 | 5 | 0 | - |
| `emit12_i2` | `cap002` | `7.443 ms` | `4.959 ms` | 12 | 7 | 3 | `11;20;15` |
| `emit24_i2` | `j3` | `14.789 ms` | `10.968 ms` | 24 | 11 | 2 | `12;24` |
| `emit24_i2` | `cap001` | `15.327 ms` | `12.832 ms` | 24 | 9 | 2 | `25;8` |
| `emit24_i2` | `cap002` | `14.633 ms` | `12.187 ms` | 24 | 11 | 4 | `11;20;15;5` |
| `emit12_i4` | `j3` | `9.577 ms` | `6.318 ms` | 12 | 6 | 2 | `24;19` |
| `emit12_i4` | `cap001` | `9.542 ms` | `7.070 ms` | 12 | 5 | 2 | `16;8` |
| `emit12_i4` | `cap002` | `8.412 ms` | `5.956 ms` | 12 | 7 | 3 | `11;20;15` |

Conclusion:

Hamming-margin refinement is rejected as the giant-sheet replacement in this
form.

- It proves the near windows carry real decoder signal: `j3` converts 7 IDs in
  the full 96-window diagnostic, and `cap002` converts 3-4 IDs in bounded
  top-N modes.
- It is much too expensive per candidate. Even the smallest useful top-12
  variants are `7.4-9.6 ms`, already above the total max target before
  recovering enough IDs.
- Quality is far short of weak trace: the bounded modes recover only `0-4`
  refined unique IDs on cases where the production weak trace recovers
  `29-30`.

Interpretation:

This rules out broad per-window payload/corner hill-climb as the next production
primitive. The decoder objective has signal, but asking it to search from poor
projection windows is too expensive. The next useful direction is a cheaper
tag-boundary/window localizer before decode: reduce the candidate count and
improve the initial quad from row/column/run/tile evidence, then use direct
decode only as validation.

### v126 Coarse-Only Hamming-Margin Split

Diagnostic code:

- same `hamming_margin` mode as v125
- `EIDOS_TILE_SEED_PROJECTION_FIT_HAMMING_CORNER_STEP=0` disables corner
  hill-climb and leaves only scale/translate scoring

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_hamming_margin_coarse_diag_20260604_codex_v126`
- sha256: `c54de7f5622ad89d926e9f2722d32add66c9de7f132f13178be32195dec6e130`

Focused output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v126_hamming_margin_coarse_giant_sheet_20260604_codex`

Result:

| Variant | Label | Diagnostic Time | Decode/Refine Time | Windows | Near Unique | Refined Unique | Refined IDs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `emit12_coarse` | `j3` | `7.017 ms` | - | 12 | 6 | 1 | `24` |
| `emit12_coarse` | `cap001` | `6.783 ms` | - | 12 | 5 | 0 | - |
| `emit12_coarse` | `cap002` | `6.012 ms` | - | 12 | 7 | 3 | `11;20;15` |
| `emit24_coarse` | `j3` | `10.895 ms` | - | 24 | 11 | 1 | `24` |
| `emit24_coarse` | `cap001` | `11.577 ms` | - | 24 | 9 | 1 | `25` |
| `emit24_coarse` | `cap002` | `8.807 ms` | - | 24 | 11 | 4 | `11;20;15;5` |

Conclusion:

Corner hill-climb is not the only problem. Disabling it saves only about
`1.4-3.7 ms` versus v125 top-N, while quality remains far below weak trace and
top-12 still costs `6.0-7.0 ms`. This rejects hamming-margin as a broad
per-window refiner even in coarse-only form. It may remain useful as a ranking
feature after a much stronger localizer reduces the candidate set, but it is not
the localizer.

## v126 Directional Boundary Localizer Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_DIRECTIONAL_QUAD_CSV`
- production detections unchanged unless the env var is set
- weak rescue disabled

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_hamming_margin_coarse_diag_20260604_codex_v126`
- sha256: `c54de7f5622ad89d926e9f2722d32add66c9de7f132f13178be32195dec6e130`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v126_directional_quad_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v126_directional_quad_tiny_giant_sheet_20260604_codex`

Purpose:

Test the existing directional side/line-fit code as the next-stage
tag-boundary localizer. This builds directional edge integrals once, selects
local vertical/horizontal side candidates around tile seeds, forms real quads,
and decodes/refines those quads.

Broad/bounded variants:

| Variant | Label | Diagnostic Time | Generated | Scored | Near Unique | Refined Unique |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `base` | `j3` | `30.200 ms` | 576 | 576 | 18 | 0 |
| `base` | `cap001` | `26.371 ms` | 576 | 576 | 16 | 0 |
| `base` | `cap002` | `25.264 ms` | 576 | 576 | 18 | 0 |
| `emit12` | `j3` | `20.702 ms` | 96 | 96 | 4 | 0 |
| `emit12` | `cap001` | `14.660 ms` | 96 | 96 | 6 | 0 |
| `emit12` | `cap002` | `14.566 ms` | 96 | 96 | 6 | 0 |

Tiny variants with `LINE_LIMIT=2`, `SAMPLE_STEP=2`, and only `8-16` quads:

| Variant | Label | Diagnostic Time | Generated | Scored | Near Unique | Refined Unique |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `tiny4` | `j3` | `7.402 ms` | 8 | 8 | 1 | 0 |
| `tiny4` | `cap001` | `6.048 ms` | 8 | 8 | 3 | 0 |
| `tiny4` | `cap002` | `6.842 ms` | 8 | 8 | 3 | 0 |
| `tiny8` | `j3` | `9.003 ms` | 16 | 16 | 4 | 0 |
| `tiny8` | `cap001` | `6.934 ms` | 16 | 16 | 5 | 0 |
| `tiny8` | `cap002` | `8.064 ms` | 16 | 16 | 6 | 0 |

Conclusion:

The existing directional boundary localizer is rejected as the giant-sheet
replacement. Even with only `8` generated/scored quads, the path costs
`6.0-7.4 ms` and converts zero exact IDs. The broad variants recover near-ID
signal, but are `14-30 ms`.

Interpretation:

The right localizer shape is not a full-frame directional edge-integral pass
plus many fitted line combinations. The next probe should localize boundaries
inside already-ranked seed windows using local row/column/run summaries from
the compact mask or raw tile scores, so evidence cost scales with candidate
windows rather than the full image.

## v127/v128 Projection Base-Only Localizer Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_ONLY=1`
- optional `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_SCALE_X100`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=none`
- production detections unchanged unless diagnostic env vars are set
- weak rescue disabled

Binary:

- v127: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_baseonly_diag_20260604_codex_v127`
- v127 sha256: `025858d24699ce47ad91f9a85255705686eec8937a9248b5fefa394a31b4940c`
- v128: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_basescale_diag_20260604_codex_v128`
- v128 sha256: `a0c89c749189acdd31f6c34c2a648f6f61622b0b55edfdea1cb78a31e386809d`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v127_projection_baseonly_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v128_projection_basescale_giant_sheet_20260604_codex`

Purpose:

Separate the cheap local projection box from the expensive scale/offset/refine
fanout. This emits one projected window per seed and measures exact/near decode
directly.

Base-only result:

| Variant | Label | Diagnostic Time | Generated | Exact Unique | Near Unique | Near IDs |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| `base12` | `j3` | `3.996 ms` | 12 | 0 | 6 | `20;13;22;15;19;5` |
| `base12` | `cap001` | `3.290 ms` | 12 | 0 | 7 | `20;24;25;26;5;8;9` |
| `base12` | `cap002` | `3.229 ms` | 12 | 0 | 7 | `12;14;15;26;19;0;5` |
| `base24` | `j3` | `4.744 ms` | 24 | 0 | 11 | `20;13;22;15;16;24;27;19;5;7;8` |
| `base24` | `cap001` | `3.864 ms` | 24 | 0 | 7 | `20;24;25;26;5;8;9` |
| `base24` | `cap002` | `4.111 ms` | 24 | 0 | 11 | `12;14;15;16;24;26;19;0;5;6;8` |

Base scale sweep, 24 windows:

| Scale | `j3` Exact/Near | `cap001` Exact/Near | `cap002` Exact/Near | Time Range |
| ---: | ---: | ---: | ---: | ---: |
| `100` | `0 / 10` | `0 / 11` | `0 / 12` | `3.905-4.686 ms` |
| `125` | `0 / 9` | `0 / 8` | `2 / 12` | `3.946-4.675 ms` |
| `150` | `0 / 10` | `0 / 8` | `0 / 14` | `3.844-4.747 ms` |
| `175` | `0 / 9` | `0 / 8` | `0 / 13` | `3.907-4.624 ms` |
| `200` | `0 / 10` | `0 / 9` | `0 / 12` | `3.878-4.657 ms` |

Conclusion:

This is the first promising cost shape in the giant-sheet branch, but not a
complete detector path.

- One projected window per seed is cheap enough for the target envelope:
  `3.2-4.7 ms` on the hard giant-sheet stills with 12-24 windows.
- It preserves strong near-ID signal, including `cap002` near ID `0`.
- Exact decode is still almost absent. Scale alone does not fix the corner/side
  problem; only `cap002` at scale `125` produced exact IDs (`14;15`).

Interpretation:

The projection base localizer is worth deeper work because it is the first
bounded method that stays near the max budget while carrying enough payload
signal. The next failure stage is **bad corners / bad side placement inside a
cheap projected window**, not candidate absence. The next probe should improve
the single projected quad using local side/border evidence inside that window,
without expanding into many scale/offset candidates or full-frame edge
integrals.

## v129 Border-Hamming Side Localizer Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=border_hamming`
- `EIDOS_TILE_SEED_PROJECTION_FIT_BORDER_HAMMING_SEARCH`
- production detections unchanged unless diagnostic env vars are set
- weak rescue disabled

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_border_hamming_diag_20260604_codex_v129`
- sha256: `cf1c0d0b497fafa222e2b4a178a4b40515ecdc0a25f885a6753f3753972e67a0`

Focused output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v129_border_hamming_giant_sheet_20260604_codex`

Purpose:

Try a one-shot local side correction inside the cheap projected window. For each
side, choose the best local border-contrast offset, intersect the four shifted
side lines, and keep the refined quad only if the hamming/margin score improves
for the near-decoded ID/rotation.

Result summary, 24 base-only windows:

| Scale | Search | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `100` | `6` | 0 | 0 | 0 | `4.195-4.901 ms` |
| `100` | `10` | 0 | 0 | 1 (`14`) | `4.220-4.961 ms` |
| `100` | `14` | 0 | 0 | 0 | `4.283-4.924 ms` |
| `125` | `6` | 0 | 0 | 0 | `4.417-5.329 ms` |
| `125` | `10` | 0 | 0 | 0 | `4.453-6.920 ms` |
| `125` | `14` | 1 (`7`) | 0 | 0 | `4.508-5.005 ms` |
| `150` | `6` | 0 | 0 | 1 (`14`) | `4.206-5.012 ms` |
| `150` | `10` | 0 | 0 | 1 (`15`) | `4.242-4.912 ms` |
| `150` | `14` | 0 | 0 | 0 | `4.339-5.037 ms` |

Conclusion:

Border-hamming side correction is rejected as the missing localizer. It keeps
cost near the target, but it converts only `0-1` refined IDs per still while the
near signal remains strong (`8-14` near IDs). Existing side-offset, edge, and
relaxed refiners showed the same pattern: cheap enough only when they recover
almost nothing, and too weak to replace weak trace.

Interpretation:

The cheap projected window is useful, but independent side offset scoring is
not enough. The next useful localizer needs a stronger geometry constraint or a
small set of structured alternatives, for example module-period/edge-spacing
fit inside one projected window, not four independently shifted sides.

## v130 Module-Shape Localizer Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=module_shape`
- `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_ONLY=1`
- `EIDOS_TILE_SEED_PROJECTION_FIT_MODULE_SHAPE_MAX`
- optional shape lists:
  - `EIDOS_TILE_SEED_PROJECTION_FIT_MODULE_SHAPE_SCALE_X100`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_MODULE_SHAPE_ASPECT_X100`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_MODULE_SHAPE_SKEW_X100`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_MODULE_SHAPE_YSKEW_X100`
- production detections unchanged unless diagnostic env vars are set
- weak rescue disabled

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_module_shape_diag_20260604_codex_v130`
- sha256: `27aec6ab4aec79001db5d9d19886233342a1925566be2481e75876067ff990fd`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v130_module_shape_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v130_module_shape_max_sweep_20260604_codex`

Purpose:

Test whether the cheap projected window can be turned into real detections by a
bounded structured quad search instead of full weak-rescue tracing. For each
near-decoded projected ROI, try a limited set of scale/aspect/skew/vertical-skew
module-shape variants and keep the quad that improves the payload hamming score.

Full shape search, 24 base-only windows, `MODULE_SHAPE_MAX=96`:

| Scale | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: |
| `100` | 3 (`24;29;7`) | 2 (`6;8`) | 1 (`29`) | `6.874-7.562 ms` |
| `125` | 2 (`15;8`) | 1 (`8`) | 2 (`14;28`) | `6.868-7.508 ms` |
| `150` | 2 (`15;8`) | 2 (`25;8`) | 4 (`14;15;27;28`) | `6.973-7.213 ms` |

Reduced shape search at scale `150`:

| Max Shapes | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: |
| `16` | 0 | 0 | 2 (`14;27`) | `4.962-6.020 ms` |
| `32` | 1 (`8`) | 1 (`8`) | 2 (`14;27`) | `5.362-5.758 ms` |
| `48` | 1 (`8`) | 1 (`8`) | 3 (`14;15;27`) | `5.969-6.306 ms` |

Stage split from the v130 CSV:

- full search fit cost is only `0.39-0.46 ms`; the extra time is decode/scoring
  fanout (`~3.6-4.6 ms` decode in the `MAX=96` run).
- reduced search brings decode/scoring down to `~1.8-3.2 ms`, but it loses most
  of the recovered IDs and still misses the `5 ms` max target on hard cases.

Conclusion:

Module-shape search is rejected as the replacement path in this form. It proves
that the base projection contains useful payload signal and that structured
quad changes can convert some near IDs, but the conversion rate is far too low:
only `1-4` refined IDs on stills that need roughly `30`, and the useful settings
cost `~7 ms`.

Interpretation:

The next path should not be another broad decode fanout. The failure is local
geometry estimation, not candidate discovery. A viable replacement needs to
derive a quad in one or two vectorized passes over the projected window, then
decode once. Good candidates:

- module-period/stripe fitting from projected 6x6/8x8 sample lines;
- integral or prefix-sum border/payload contrast for many offsets at once;
- NEON lane-packed threshold/black-white votes across the whole module grid;
- a low-res contrast normalization/mask only if it produces better side/module
  geometry before decode, not as another expensive fallback branch.

## Slow-Still Stage Attribution Snapshot - 2026-06-04

Source:

- v113 production-shaped run:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v113_rerun_slow_still_analysis_20260604_codex`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diffid_dedup_profile_neon_20260604_codex_v113`
- sha256:
  `f612eebf0e10dc1fb8d1db663f231fe67e20c60158efd34847b2de2ec3f2e613`

| Still | Total | Base Mask/CCL/ROI | Decode+Post Bucket | Weak Rescue | Weak Mask | Weak Proposal | Weak Trace | Weak Decode | Weak Area | Weak ROIs | Detections |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `j3` | `16.611 ms` | `2.381 ms` | `14.841 ms` | `14.707 ms` | `3.508 ms` | `0.477 ms` | `9.330 ms` | `0.107 ms` | 1351680 | 2 | 30 |
| `cap001` | `11.899 ms` | `2.074 ms` | `10.415 ms` | `10.149 ms` | `2.943 ms` | `0.364 ms` | `5.311 ms` | `0.115 ms` | 1013760 | 2 | 30 |
| `j4` | `11.817 ms` | `3.665 ms` | `9.943 ms` | `9.777 ms` | `1.319 ms` | `1.270 ms` | `3.725 ms` | `0.169 ms` | 414471 | 42 | 30 |
| `cap002` | `10.868 ms` | `1.550 ms` | `9.848 ms` | `9.715 ms` | `1.547 ms` | `0.702 ms` | `6.128 ms` | `0.108 ms` | 921600 | 1 | 29 |
| `cap021` | `10.623 ms` | `1.596 ms` | `9.620 ms` | `9.497 ms` | `1.571 ms` | `0.528 ms` | `5.456 ms` | `0.105 ms` | 921600 | 1 | 29 |
| `cap010` | `9.686 ms` | `1.618 ms` | `8.703 ms` | `7.918 ms` | `1.495 ms` | `0.513 ms` | `3.603 ms` | `0.113 ms` | 662400 | 1 | 30 |
| `cap016` | `8.594 ms` | `1.340 ms` | `7.675 ms` | `7.440 ms` | `1.621 ms` | `0.255 ms` | `4.558 ms` | `0.158 ms` | 630732 | 2 | 14 |
| `c3` | `8.428 ms` | `1.467 ms` | `7.503 ms` | `7.393 ms` | `1.586 ms` | `0.288 ms` | `4.154 ms` | `0.084 ms` | 1013760 | 2 | 19 |
| `m5` | `7.618 ms` | `0.935 ms` | `7.029 ms` | `6.923 ms` | `0.908 ms` | `0.247 ms` | `4.506 ms` | `0.098 ms` | 307200 | 1 | 29 |
| `m2` | `5.737 ms` | `1.150 ms` | `5.025 ms` | `4.924 ms` | `0.900 ms` | `0.277 ms` | `2.497 ms` | `0.071 ms` | 307200 | 1 | 29 |
| `m1` | `5.385 ms` | `0.984 ms` | `4.786 ms` | `4.682 ms` | `0.887 ms` | `0.248 ms` | `2.352 ms` | `0.065 ms` | 307200 | 1 | 29 |

Conclusion:

The still tail is weak rescue. Decode itself is not the expensive part in the
slow path; weak-rescue trace area is. The current best production detector gets
quality by allowing full/large ROI tracing, and that makes a sub-`5 ms` max
impossible on stills. Replacing weak rescue has to mean replacing large-area
trace with a bounded local geometry solver, not adding another fallback after
trace.

## v131 Joint-Side Hamming Localizer Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=joint_side_hamming`
- `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_ONLY=1`
- `EIDOS_TILE_SEED_PROJECTION_FIT_JOINT_SIDE_SEARCH`
- `EIDOS_TILE_SEED_PROJECTION_FIT_JOINT_SIDE_ROUNDS`
- `EIDOS_TILE_SEED_PROJECTION_FIT_JOINT_SIDE_CENTER_DIST`
- production detections unchanged unless diagnostic env vars are set
- weak rescue disabled

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_joint_side_hamming_diag_20260604_codex_v131`
- sha256: `7f04730a02766e31872cc7be582f89e51a6014015143d5ce51f39d0944288a31`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v131_joint_side_hamming_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v131_joint_side_hamming_small_sweep_20260604_codex`

Purpose:

Replace broad v130 shape fanout with a bounded four-side geometry search. The
refiner preserves the projected side directions, moves each side inward/outward
with coordinate descent, scores candidates against the near-decoded expected
bit grid using payload hamming margin, then exact-decodes once.

Full 24-window run, `search=12`, `rounds=2`:

| Scale | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: |
| `100` | 1 (`24`) | 0 | 0 | `5.109-5.684 ms` |
| `125` | 1 (`15`) | 0 | 1 (`15`) | `5.074-5.863 ms` |
| `150` | 1 (`15`) | 0 | 4 (`12;14;0;9`) | `5.255-5.738 ms` |

Small sweep at scale `150`:

| Windows | Search | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `12` | `6` | 1 (`15`) | 0 | 0 | `3.846-4.699 ms` |
| `12` | `8` | 1 (`15`) | 0 | 0 | `3.835-4.491 ms` |
| `16` | `6` | 1 (`15`) | 0 | 1 (`9`) | `4.318-4.951 ms` |
| `16` | `8` | 1 (`15`) | 0 | 0 | `4.400-4.964 ms` |

Important row:

- `cap002`, full 24-window scale `150`, rank `18`:
  near ID `0`, rotation `2`, hamming `2` became refined exact ID `0`,
  rotation `2`, hamming `0`.
- This is the explicit ID missing in the v113 best production-shaped detector,
  so the signal is real enough to keep the geometry family alive.

Conclusion:

Joint-side hamming is better than v130 on cost and proves a real missing-ID
repair on `cap002`, but it is still rejected as a detector replacement:

- 24 windows stays above the `5 ms` max target on the hard stills.
- Sub-`5 ms` settings recover only `0-1` IDs and miss `cap001` entirely.
- It still depends on per-candidate hamming scoring after near decode.

Interpretation:

This narrows the next target: the successful movement is side geometry, not
module-shape fanout. A viable production replacement should compute side
positions from image evidence directly and cheaply, then use hamming only as a
verification step. The next diagnostic should derive side offsets from
vectorizable stripe/border profiles over the projected window and avoid
coordinate-descent hamming scoring per side.

## v132 Stripe-Profile Side Localizer Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=stripe_profile`
- `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_ONLY=1`
- `EIDOS_TILE_SEED_PROJECTION_FIT_STRIPE_SEARCH`
- `EIDOS_TILE_SEED_PROJECTION_FIT_STRIPE_COARSE_STEP`
- `EIDOS_TILE_SEED_PROJECTION_FIT_STRIPE_OFFSET_PENALTY_X100`
- optional `EIDOS_TILE_SEED_PROJECTION_FIT_STRIPE_NO_HAMMING_GATE`
- production detections unchanged unless diagnostic env vars are set
- weak rescue disabled

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_stripe_profile_diag_20260604_codex_v132`
- sha256: `b36d3990069194313974dba57c544bfacb1b70b7f275f3785421710cc4b1605c`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v132_stripe_profile_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v132_stripe_profile_nogate_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v132_stripe_plus_joint_giant_sheet_20260604_codex`

Purpose:

Try to derive side offsets from image evidence before hamming search. The
diagnostic searches a wider normal-direction stripe profile around each
projected side using border contrast, builds one quad from the four offsets,
and then verifies with payload hamming margin. This was intended to replace the
v131 coordinate-descent hamming loop with a vectorizable profile pass.

Stripe profile, 24 windows, scale `150`, hamming gate enabled:

| Search | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: |
| `24` | 0 | 0 | 0 | `4.866-5.479 ms` |
| `32` | 0 | 0 | 0 | `5.011-5.606 ms` |
| `48` | 0 | 0 | 0 | `5.295-5.831 ms` |

Stripe profile with hamming gate disabled:

| Search | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: |
| `24` | 0 | 0 | 0 | `5.338-6.034 ms` |
| `48` | 0 | 0 | 0 | `5.575-6.522 ms` |

Stripe profile followed by v131 joint-side hamming:

| Mode | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| --- | ---: | ---: | ---: | ---: |
| `stripe_profile+joint_side_hamming` | 1 (`15`) | 0 | 4 (`14;15;24;0`) | `6.093-6.509 ms` |

Conclusion:

Stripe-profile side localization is rejected. The no-gate run still decodes
zero exact IDs, so the failure is the side offsets themselves, not the hamming
gate. Chaining into joint hamming can recover `cap002` ID `0`, but only by
paying more than v131 and still missing `cap001`.

Interpretation:

The useful recovery in this family is still hamming-guided side movement, not
raw border-profile side picking. Simple border/stripe contrast is not stable
enough on the dim giant-sheet stills. The next local geometry probe needs a
stronger constraint than independent side contrast:

- estimate module period from several projected payload/border sample lines;
- score all four sides jointly from expected black border and white quiet-zone
  structure;
- or build a small integral/prefix representation inside the projected window
  so many side/period hypotheses can be evaluated in one cheap pass.

## v133 Structure-Profile Side Localizer Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=structure_profile`
- `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_ONLY=1`
- `EIDOS_TILE_SEED_PROJECTION_FIT_STRUCTURE_SEARCH`
- `EIDOS_TILE_SEED_PROJECTION_FIT_STRUCTURE_ROUNDS`
- `EIDOS_TILE_SEED_PROJECTION_FIT_STRUCTURE_CENTER_DIST`
- production detections unchanged unless diagnostic env vars are set
- weak rescue disabled

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_structure_profile_diag_20260604_codex_v133`
- sha256: `39b1523795eb2fdf1a33c4686902555812546b9f2d198e6e58554c48ac816f12`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v133_structure_profile_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v133_structure_profile_small_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v133_structure_plus_joint_giant_sheet_20260604_codex`

Purpose:

Test whether expected tag structure can localize sides more cheaply than v131's
hamming-margin search. The score samples the full expected marker structure:
payload white/black bits from the near-decoded grid, black border, and outside
quiet-zone contrast. Side offsets are moved by coordinate descent using this
contrast score, then the existing projection diagnostic exact-decodes the
refined quad once.

24-window run, scale `150`:

| Search | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: |
| `8` | 0 | 0 | 0 | `5.269-5.808 ms` |
| `12` | 0 | 0 | 1 (`14`) | `5.282-5.851 ms` |
| `16` | 0 | 0 | 1 (`12`) | `5.437-5.902 ms` |
| `24` | 0 | 0 | 0 | `5.212-5.818 ms` |

Small-window run, scale `150`:

| Windows | Search | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `12` | `8` | 0 | 0 | 0 | `3.931-4.594 ms` |
| `12` | `12` | 0 | 0 | 0 | `3.903-4.556 ms` |
| `16` | `8` | 0 | 0 | 0 | `4.403-5.080 ms` |
| `16` | `12` | 0 | 0 | 0 | `4.388-5.600 ms` |

Structure profile followed by v131 joint-side hamming:

| Mode | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| --- | ---: | ---: | ---: | ---: |
| `structure_profile+joint_side_hamming` | 1 (`24`) | 0 | 3 (`14;15;0`) | `6.185-6.542 ms` |

Conclusion:

Structure-profile side localization is rejected as a replacement. It is stronger
than raw stripe contrast but still not strong enough: it recovers at most one
ID by itself, loses all recovery under sub-`5 ms` small-window settings, and the
combined mode only recovers real misses after paying the v131 hamming cost plus
extra overhead.

Interpretation:

The consistent pattern across v129-v133 is now clear:

- cheap projected windows preserve near-ID signal;
- pure image-contrast side placement does not produce accurate enough corners;
- hamming-guided side movement can repair real misses, including `cap002` ID
  `0`, but only with too much per-candidate work and too little coverage.

The next useful path is not another scalar side-offset scorer. It should reduce
the candidate set before hamming-guided movement, or make hamming-guided
movement cheaper with shared samples/prefix data. A promising next probe is to
precompute the projected module sample values once per ROI, then evaluate many
side/scale hypotheses against those cached values instead of resampling the
image for every candidate.

## v134 Fast Joint-Side Hamming Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=joint_side_fast_hamming`
- `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_ONLY=1`
- `EIDOS_TILE_SEED_PROJECTION_FIT_FAST_JOINT_SEARCH`
- `EIDOS_TILE_SEED_PROJECTION_FIT_FAST_JOINT_ROUNDS`
- `EIDOS_TILE_SEED_PROJECTION_FIT_FAST_JOINT_CENTER_DIST`
- production detections unchanged unless diagnostic env vars are set
- weak rescue disabled

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_fast_joint_hamming_diag_20260604_codex_v134`
- sha256: `596742f386fbfe2a5ed6f9b2b23454bbc879e07a95ecd1367761437461a0e809`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v134_fast_joint_hamming_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v134_fast_joint_hamming_small_giant_sheet_20260604_codex`

Purpose:

Keep the v131 joint-side geometry search but make the hamming-side score
cheaper. The v134 score samples the expected payload cells once, computes
expected black/white means, thresholds at their midpoint, counts mismatches,
and uses black/white separation as a tie-break. This removes the per-hypothesis
threshold sort/margin loop from v131.

24-window run, scale `150`:

| Search | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: |
| `8` | 0 | 0 | 2 (`14;24`) | `4.729-5.438 ms` |
| `12` | 1 (`15`) | 0 | 1 (`14`) | `4.665-5.411 ms` |
| `16` | 1 (`15`) | 0 | 1 (`12`) | `4.609-8.670 ms` |

Small-window run, scale `150`:

| Windows | Search | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `12` | `8` | 0 | 0 | 0 | `3.675-4.408 ms` |
| `12` | `12` | 1 (`15`) | 0 | 0 | `3.636-4.472 ms` |
| `16` | `8` | 0 | 0 | 0 | `3.991-4.678 ms` |
| `16` | `12` | 1 (`15`) | 0 | 0 | `3.989-4.699 ms` |

Conclusion:

Fast joint-side hamming is rejected as a replacement. It gets the cost closer
to the target and shows that the hamming-guided side search can be made much
cheaper, but the simplified score loses the important v131 behavior:

- no recovery of `cap002` ID `0`;
- no recovery on `cap001`;
- sub-`5 ms` small-window settings recover only `j3` ID `15`.

Interpretation:

The missing ingredient in v131 is not merely "any hamming-like objective"; the
threshold/margin details matter for the dim stills. The next viable
optimization should preserve v131's hamming-margin decision quality while
removing repeated image sampling. That points to cached per-hypothesis sample
planes or a prefix/integral representation of the projected marker grid, not
to replacing the score with a much simpler threshold proxy.

## v135 Cached-Threshold Joint-Side Hamming Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=joint_side_cached_hamming`
- `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_ONLY=1`
- `EIDOS_TILE_SEED_PROJECTION_FIT_CACHED_JOINT_SEARCH`
- `EIDOS_TILE_SEED_PROJECTION_FIT_CACHED_JOINT_ROUNDS`
- `EIDOS_TILE_SEED_PROJECTION_FIT_CACHED_JOINT_CENTER_DIST`
- production detections unchanged unless diagnostic env vars are set
- weak rescue disabled

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_cached_joint_hamming_diag_20260604_codex_v135`
- sha256: `7de2f557db66a44567eb916a23a7c5a69e6c6e6822db4a10b88ccd5f92a5c622`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v135_cached_joint_hamming_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v135_cached_joint_hamming_small_giant_sheet_20260604_codex`

Purpose:

Test a middle ground between v131 and v134. v131's hamming-margin threshold
sweep was the first side-movement family that repaired a real critical miss,
but it was too expensive. v134 made the scorer cheap but lost the important
recovery. v135 caches the threshold candidates from the base projected quad and
then evaluates each side-offset hypothesis with v131-style mismatches, margin,
and separation using that fixed threshold set. This avoids sorting candidate
payload values for every side hypothesis while preserving more of v131's score.

24-window run, scale `150`:

| Search | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: |
| `8` | 1 (`15`) | 0 | 3 (`14;15;24`) | `5.013-5.719 ms` |
| `12` | 1 (`15`) | 0 | 3 (`12;14;9`) | `5.126-5.526 ms` |
| `16` | 1 (`15`) | 0 | 3 (`12;14;0`) | `5.020-5.683 ms` |

Small-window run, scale `150`:

| Windows | Search | `j3` Refined | `cap001` Refined | `cap002` Refined | Time Range |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `12` | `8` | 1 (`15`) | 0 | 0 | `3.871-4.415 ms` |
| `12` | `12` | 1 (`15`) | 0 | 0 | `3.888-4.556 ms` |
| `12` | `16` | 1 (`15`) | 0 | 0 | `3.821-4.431 ms` |
| `16` | `8` | 1 (`15`) | 0 | 0 | `4.240-5.341 ms` |
| `16` | `12` | 1 (`15`) | 0 | 2 (`12;9`) | `4.341-4.852 ms` |
| `16` | `16` | 1 (`15`) | 0 | 1 (`12`) | `4.221-4.964 ms` |

Conclusion:

Cached-threshold joint hamming is promising but still rejected as a production
replacement. It recovers `cap002` ID `0` in the 24-window search-`16` setting
at `5.193 ms`, so it preserves the important v131 behavior better than v134.
It also has usable sub-`5 ms` settings that recover some IDs. However:

- the critical `cap002` ID `0` recovery is not present under the sub-`5 ms`
  small-window settings;
- `cap001` remains unrecovered;
- coverage is still only `1-3` IDs on stills that need around `30`.

Interpretation:

This is the best evidence so far that the v131 path can be made cheaper without
losing all quality. The next hardening direction should keep the v131/v135
threshold-margin objective, but reduce candidate count before search or cache
the module sample plane more aggressively. A useful next probe is ranking near
candidates by threshold-margin promise and running cached joint-side search
only on the top few near IDs, instead of spending fixed work across all
projected windows.

## v136 Rank-Limited Cached Joint-Side Hamming Diagnostic - 2026-06-04

Diagnostic code:

- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=joint_side_cached_hamming`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_LIMIT`
- `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_ONLY=1`
- `EIDOS_TILE_SEED_PROJECTION_FIT_CACHED_JOINT_SEARCH`
- `EIDOS_TILE_SEED_PROJECTION_FIT_CACHED_JOINT_ROUNDS`
- production detections unchanged unless diagnostic env vars are set
- weak rescue disabled

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_cached_joint_ranklimit_diag_20260604_codex_v136`
- sha256: `ab614249217e322361a9ddd85da879104bf237ac23342cf453875256dfde226a`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v136_cached_joint_ranklimit_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v136_cached_joint_ranklimit_j3_variants_20260604_codex`

Purpose:

Test whether v135's critical recovery can move under the `5 ms` max by
refining only the first `N` projected windows. The `cap002` ID `0` row in v135
was at projection rank `18`, so limits around `19-22` are the smallest useful
cutoffs for that failure.

Rank-limit sweep, scale `150`, search `16`, 24 generated windows:

| Refine Limit | `j3` Refined / Time | `cap001` Refined / Time | `cap002` Refined / Time |
| ---: | --- | --- | --- |
| `18` | 1 (`15`) / `5.293 ms` | 0 / `4.884 ms` | 1 (`12`) / `4.659 ms` |
| `19` | 1 (`15`) / `5.455 ms` | 0 / `4.771 ms` | 2 (`12;0`) / `4.804 ms` |
| `20` | 1 (`15`) / `5.408 ms` | 0 / `5.051 ms` | 2 (`12;0`) / `4.795 ms` |
| `22` | 1 (`15`) / `5.638 ms` | 0 / `4.932 ms` | 3 (`12;14;0`) / `4.993 ms` |
| `24` | 1 (`15`) / `5.447 ms` | 0 / `5.244 ms` | 3 (`12;14;0`) / `5.019 ms` |

`j3` scale variants, search `16`:

| Scale | Limit | Refined IDs | Time |
| ---: | ---: | --- | ---: |
| `100` | `18` | `24;5` | `5.293 ms` |
| `100` | `20` | `24;5` | `5.456 ms` |
| `125` | `18` | `15` | `5.668 ms` |
| `125` | `20` | `15` | `5.560 ms` |
| `150` | `18` | `15` | `5.526 ms` |
| `150` | `20` | `15` | `5.666 ms` |

Conclusion:

Rank limiting is a real diagnostic improvement for the critical `cap002` still:
`cap002` recovers explicit missing ID `0` under `5 ms` at limits `19`, `20`,
and `22`. This is the first sub-`5 ms` recovery of that critical ID in the
projection/cached-joint family.

It is not production-capable:

- `j3` remains above `5 ms` even when rank-limited;
- `cap001` remains at zero recovered refined IDs;
- total recovery is still far below the needed still quality.

Interpretation:

The cached joint-side hamming family is worth further hardening, but the next
work has to reduce generated candidates or avoid fixed 24-window near decode on
large stills. Rank cutoff alone can save `cap002`, but the 1280x960 `j3` tail
needs fewer candidate windows, cheaper near scoring, or parallel/SIMD sample
evaluation before this can become a production replacement for weak rescue.

## v136 Emit-Limit Cached Joint-Side Hamming Diagnostic - 2026-06-04

Diagnostic code:

- binary and sha same as v136 rank-limited diagnostic:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_cached_joint_ranklimit_diag_20260604_codex_v136`
- sha256: `ab614249217e322361a9ddd85da879104bf237ac23342cf453875256dfde226a`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=joint_side_cached_hamming`
- `EIDOS_TILE_SEED_PROJECTION_FIT_EMIT_LIMIT`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_LIMIT`
- weak rescue disabled

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v136_cached_joint_emitlimit_giant_sheet_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v136_cached_joint_emitlimit_rerun_20260604_codex`

Purpose:

Check whether reducing generated projected windows, not only refined windows,
can keep the cached-joint family under the `5 ms` still max. Prior v136 still
near-decoded all 24 windows; this run reduces both emitted windows and refined
windows.

Emit-limit sweep:

| Case | Emit/Refine | Scale | Time | Near Unique | Refined IDs |
| --- | ---: | ---: | ---: | ---: | --- |
| `j3` | `18` | `100` | `4.937 ms` | 9 | `24;5` |
| `j3` | `19` | `100` | `5.649 ms` | 9 | `24;5` |
| `j3` | `20` | `100` | `6.077 ms` | 9 | `24;5` |
| `cap001` | `18` | `150` | `4.522 ms` | 7 | - |
| `cap001` | `20` | `150` | `4.677 ms` | 8 | - |
| `cap002` | `18` | `150` | `4.344 ms` | 10 | `12` |
| `cap002` | `19` | `150` | `4.500 ms` | 10 | `12;0` |
| `cap002` | `20` | `150` | `5.147 ms` | 11 | `12;0` |
| `cap002` | `22` | `150` | `4.784 ms` | 12 | `12;14;0` |

Stability rerun:

| Case | Emit/Refine | Reps | Time Range | Refined IDs |
| --- | ---: | ---: | ---: | --- |
| `j3` | `18` | 3 | `4.939-4.988 ms` | `24;5` |
| `cap001` | `20` | 3 | `4.624-4.702 ms` | - |
| `cap002` | `19` | 3 | `4.462-4.470 ms` | `12;0` |
| `cap002` | `22` | 3 | `4.872-4.885 ms` | `12;14;0` |

Conclusion:

Emit limiting is the strongest timing result in this branch:

- `j3` is stable under `5 ms` at emit/refine `18` while recovering two IDs.
- `cap002` reliably recovers explicit missing ID `0` under `5 ms` at
  emit/refine `19`, and recovers `12;14;0` under `5 ms` at emit/refine `22`.
- `cap001` is under budget but still recovers zero refined IDs.

This is still a diagnostic, not a production detector. The quality gap remains
large, and the per-image best settings differ (`j3` prefers scale `100`, while
`cap002` uses scale `150`). The productive next question is why `cap001` near
IDs do not convert under cached joint-side movement, because timing is now close
enough that the remaining blocker is quality/corner geometry, not only cost.

## v136 Cap001 Scale/Search Diagnostic - 2026-06-04

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_cached_joint_ranklimit_diag_20260604_codex_v136`
- sha256: `ab614249217e322361a9ddd85da879104bf237ac23342cf453875256dfde226a`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v136_cap001_scale_search_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v136_cap001_scale200_rerun_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v136_hard_still_bestcase_by_label_20260604_codex`

Purpose:

Classify why `cap001` did not convert under cached joint-side movement. Prior
CSV rows showed many near IDs with hamming `2`, but all lower-scale projected
windows failed exact decode after side movement. This sweep tests whether the
projection window was simply too small or badly centered for side-only
correction.

Scale/search sweep, 24 emitted/refined windows:

| Scale | Search `12` | Search `16` | Search `24` |
| ---: | --- | --- | --- |
| `80` | 0 IDs / `5.209 ms` | 0 IDs / `5.315 ms` | 0 IDs / `5.283 ms` |
| `100` | 0 IDs / `5.185 ms` | 0 IDs / `5.242 ms` | 0 IDs / `5.227 ms` |
| `125` | 0 IDs / `5.146 ms` | 0 IDs / `5.010 ms` | 0 IDs / `4.968 ms` |
| `150` | 0 IDs / `5.100 ms` | 0 IDs / `5.014 ms` | 0 IDs / `4.900 ms` |
| `175` | 0 IDs / `5.249 ms` | 0 IDs / `5.018 ms` | 0 IDs / `4.994 ms` |
| `200` | 0 IDs / `5.169 ms` | 1 (`25`) / `4.956 ms` | 1 (`25`) / `4.919 ms` |

Scale `200` rerun:

| Search | Reps | Time Range | Refined IDs | Converting Row |
| ---: | ---: | ---: | --- | --- |
| `16` | 3 | `4.985-5.385 ms` | `25` | rank `19`, near `25/3/2`, refined `25/3/0` |
| `24` | 3 | `4.881-4.941 ms` | `25` | rank `19`, near `25/3/2`, refined `25/3/0` |
| `32` | 3 | `4.943-5.246 ms` | - | - |

Interpretation:

`cap001` is not unreachable. It needs a much larger projection scale (`200`)
before side-only cached hamming can convert even one tag. That points to bad
initial projected window geometry, not lack of near-ID evidence. The lower
scales carry near IDs but leave the side-offset search outside the basin needed
for exact corners.

Best-case-by-label diagnostic:

| Case | Scale | Emit/Refine | Search | Time | Refined IDs |
| --- | ---: | ---: | ---: | ---: | --- |
| `j3` | `100` | `18` | `16` | `4.973 ms` | `24;5` |
| `cap001` | `200` | `24` | `24` | `4.962 ms` | `25` |
| `cap002` | `150` | `22` | `16` | `5.490 ms` | `12;14;0` |

Conclusion:

This branch now has evidence that each hard still can recover at least one real
ID with cached joint-side movement, but not with one setting:

- `j3` prefers smaller projection scale (`100`) and fewer windows.
- `cap001` needs larger projection scale (`200`) and wider side search.
- `cap002` needs enough emitted windows to include rank `18+` and scale `150`.

## v137 Fixed Multiscale Base Diagnostic - 2026-06-04

Source:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_multiscale_base_diag_20260604_codex_v137`
- sha256:
  `8f4f1cb4903ce10c318c18d5dbe44829537c5817c6547da31c9e4d0078fab850`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v137_multiscale_base_hard_stills_20260604_codex`
- CSV output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v137_multiscale_base_hard_stills_csv_20260604_codex`
- fixed multiscale env:
  `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_ONLY=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_SCALE_X100=100`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_SCALES_X100=100,150,200`
- common detector args:
  `--profile cm5-universal-3000`, `--disable-weak-rescue`,
  `--sampled-tag-tile-seed-rois`,
  `--sampled-tag-tile-seed-direct-rois`,
  `--sampled-tag-tile-seed-direct-grid-rois`,
  `--sampled-tag-max-rois 64`,
  `--sampled-tag-max-tile-seeds 192`,
  `--sampled-tag-min-side 44`,
  `--sampled-tag-max-side 220`,
  `--sampled-tag-roi-pad-x100 40`
- runtime:
  `RAYON_NUM_THREADS=4`

Uniform fixed-multiscale total-only sweep, without weak rescue:

| Still | Emit/Refine | Search | Total | Normal Detections |
| --- | ---: | ---: | ---: | ---: |
| `j3` | 24 | 16 | `6.71 ms` | 5 |
| `j3` | 24 | 24 | `6.81 ms` | 5 |
| `j3` | 30 | 16 | `6.67 ms` | 5 |
| `j3` | 30 | 24 | `6.07 ms` | 5 |
| `j3` | 36 | 16 | `6.09 ms` | 5 |
| `j3` | 36 | 24 | `6.07 ms` | 5 |
| `cap001` | 24 | 16 | `12.31 ms` | 4 |
| `cap001` | 24 | 24 | `12.11 ms` | 4 |
| `cap001` | 30 | 16 | `12.05 ms` | 4 |
| `cap001` | 30 | 24 | `11.98 ms` | 4 |
| `cap001` | 36 | 16 | `12.15 ms` | 4 |
| `cap001` | 36 | 24 | `12.81 ms` | 4 |
| `cap002` | 24 | 16 | `6.20 ms` | 6 |
| `cap002` | 24 | 24 | `6.13 ms` | 6 |
| `cap002` | 30 | 16 | `9.50 ms` | 6 |
| `cap002` | 30 | 24 | `6.47 ms` | 6 |
| `cap002` | 36 | 16 | `6.12 ms` | 6 |
| `cap002` | 36 | 24 | `6.08 ms` | 6 |

Projection CSV representative rows, with 24 emitted/refined windows:

| Still | Search | Projection Elapsed | Fit | Decode | Generated | Exact IDs | Near IDs | Refined IDs |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| `j3` | 16 | `5.607 ms` | `0.245 ms` | `2.135 ms` | 24 | `23` | `11;12;13;23;25;26;27;29;5` | `12;23;26` |
| `cap001` | 24 | `5.042 ms` | `0.235 ms` | `2.384 ms` | 24 | - | `0;12;15;22;24;26;27;29;3;5;6;8` | - |
| `cap002` | 16 | `4.748 ms` | `0.210 ms` | `2.122 ms` | 24 | - | `0;13;15;21;26;27;28;29;5` | `15` |

Row-level read:

- `cap001` has the clearest failure: all 24 multiscale windows have near-ID
  signal, including scale-`200` windows, but cached side hamming converts none.
- `cap002` still sees the critical near ID `0` at rank `12`, scale `100`, but
  this uniform multiscale ordering/refiner does not convert it; it only converts
  ID `15` at ranks `13` and `22`.
- `j3` converts a few IDs at deeper ranks and larger scales, but the diagnostic
  elapsed time is already around the sub-`5 ms` ceiling before being integrated
  into the detector.

Verdict:

Fixed multiscale base windows are useful evidence probes, not a production
replacement. They confirm that candidate discovery is not the hard part: the
near-ID signal is available. The hard part is still local geometry conversion.
More candidate windows or more scales regress latency unless the refiner becomes
much cheaper and more reliable.

The current slow-still max problem still traces back to the v113 weak-rescue
path: broad weak trace over giant ROIs is too expensive, while the attempted
bounded replacement has not yet matched weak-rescue quality. The next productive
work is a new local geometry/refinement kernel, not more ROI fanout.

## v137/v138 Refiner Conversion Probes - 2026-06-04

Source binaries:

- v137:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_multiscale_base_diag_20260604_codex_v137`
- v137 sha256:
  `8f4f1cb4903ce10c318c18d5dbe44829537c5817c6547da31c9e4d0078fab850`
- v138:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_unique_near_refine_diag_20260604_codex_v138`
- v138 sha256:
  `43dcb3ed1daf99223d7e7b58926f8459db921dc5a28972f0ed1d1aa05eccb8d2`

Diagnostic outputs:

- cap001 deep rank probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v137_cap001_deep_rank_probe_20260604_codex`
- cap001 refiner mode probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v137_cap001_refiner_mode_probe_20260604_codex`
- fast-joint bounded hard-still probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v137_fast_joint_rank19_hard_stills_20260604_codex`
- chain refiner hard-still probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v137_chain_refiner_hard_stills_20260604_codex`
- unique-near fast+hamming probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v138_unique_near_fast_hamming_hard_stills_20260604_codex`

Common command shape:

- `--profile cm5-universal-3000`
- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- `--sampled-tag-max-rois 64`
- `--sampled-tag-max-tile-seeds 192`
- `--sampled-tag-min-side 44`
- `--sampled-tag-max-side 220`
- `--sampled-tag-roi-pad-x100 40`
- fixed base scales:
  `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_ONLY=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_SCALE_X100=100`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_SCALES_X100=100,150,200`
- runtime:
  `RAYON_NUM_THREADS=4`

Cap001 deep rank finding:

| Emit | Projection Elapsed | Decode | Generated | Near ID `25` Rows | Refined IDs |
| ---: | ---: | ---: | ---: | --- | --- |
| 36 | `6.237 ms` | `3.468 ms` | 36 | ranks `27`, `33` | - |
| 48 | `7.295 ms` | `4.523 ms` | 48 | ranks `27`, `33` | - |
| 72 | `9.594 ms` | `6.657 ms` | 72 | ranks `27`, `33`, `58` | - |
| 96 | `11.746 ms` | `8.664 ms` | 96 | ranks `27`, `33`, `58`, `82`, `83`, `88`, `89` | - |

Interpretation: cap001 ID `25` evidence exists, but the cached joint-side
hamming refiner does not convert it even when it is given 96 windows. This is
a local geometry/refinement failure, not only a candidate-discovery failure.

Cap001 refiner mode probe at 96 windows:

| Mode | Projection Elapsed | Refined IDs | ID `25` |
| --- | ---: | --- | --- |
| `joint_side_cached_hamming` | `11.776 ms` | - | no |
| `joint_side_hamming` | `12.612 ms` | - | no |
| `joint_side_fast_hamming` | `10.669 ms` | `25;8` | yes |
| `hamming` | `60.894 ms` | `25;27;0;8` | yes |
| `module_shape` | `31.352 ms` | `20;25;5;8` | yes |
| `grid_wide+hamming` | `100.114 ms` | `12;22;25;27;5;8` | yes |

The useful signal is that the cheap fast-joint score can convert cap001 ID
`25`, but only after enough ranked windows are emitted. The expensive hamming
and module-shape modes are diagnostic proof of convertibility, not viable
production paths as written.

Fast-joint bounded hard-still probe:

| Still | Emit/Search | Projection Elapsed | Refined IDs | Read |
| --- | --- | ---: | --- | --- |
| `cap001` | `19/24` | `4.291 ms` | `25;8` | promising cap001 recovery |
| `cap002` | `19/16` | `4.133 ms` | `21` | misses critical ID `0` |
| `cap002` | `24/16` | `4.392 ms` | `21;15` | misses critical ID `0` |
| `j3` | `19/16` | `5.053 ms` | `12;26` | borderline |
| `j3` | `24/16` | `5.326 ms` | `12;23;26` | over target |

Chained cheap modes:

- `fast+cached` and `fast+joint` stay much cheaper than `fast+hamming`, but
  still do not recover cap002 ID `0`.
- `fast+hamming` recovers cap002 ID `0`, but costs `11.076-17.362 ms` before
  v138 unique-near gating.

Cap002 ID `0` conversion row for `fast+hamming`:

| Emit/Search | Rank | Seed | Scale | Near | Refined | ROI |
| --- | ---: | ---: | ---: | --- | --- | --- |
| `19/16` | 12 | 4 | 100 | `0/2` | `0/0` | `656:335:208:208` |
| `19/24` | 12 | 4 | 100 | `0/2` | `0/0` | `656:335:208:208` |

v138 added diagnostic env
`EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_UNIQUE_NEAR=1`, which only refines the
first occurrence of each near-decoded ID.

Unique-near `fast+hamming` results:

| Still | Emit/Search | Projection Elapsed | Decode | Refined IDs | Verdict |
| --- | --- | ---: | ---: | --- | --- |
| `cap002` | `19/16` | `8.772 ms` | `6.093 ms` | `13;21;0` | recovers ID `0`, still too slow |
| `cap002` | `19/24` | `8.516 ms` | `5.901 ms` | `13;21;0` | recovers ID `0`, still too slow |
| `cap001` | `30/16` | `13.343 ms` | `10.666 ms` | `25;0` | recovers ID `25`, too slow |
| `cap001` | `30/24` | `13.379 ms` | `10.605 ms` | `25;8` | recovers ID `25`, too slow |
| `j3` | `19/16` | `9.090 ms` | `5.779 ms` | `12;13` | too slow |

Conclusion:

Unique-near gating is not enough. It reduces duplicate expensive repair work,
but a scalar hamming/corner search over even one occurrence of each near ID is
still above the still max target. The production path cannot be "cheap refiner
plus occasional current hamming" unless the hamming repair itself is replaced
with a much cheaper kernel.

Current narrowed failure:

- Candidate evidence exists.
- Near decode can identify plausible IDs, including cap002 ID `0` and cap001
  ID `25`.
- Cheap side movement can fix some cases but not cap002 ID `0`.
- The robust conversion operation exists but is too expensive by roughly
  `2x-3x` even after unique-near gating.

Next productive work:

- replace scalar corner/shape hamming search with a bounded vector-style repair:
  score a small fixed set of side/corner variants using precomputed sample
  coordinates and one threshold per near candidate;
- avoid sorting/recomputing threshold sets per variant;
- compute expected-bit mismatch masks in packed form, then only run final decode
  on the top one or two variants.

## v139/v140 Packed Variant Refiner Diagnostic - 2026-06-04

Source binaries:

- v139:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_variant_pack_diag_20260604_codex_v139`
- v139 sha256:
  `87c45a383a330b3db66828248baac29ba666be2e77933b47687ee55c64047258`
- v140:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_variant_pack_yskew_diag_20260604_codex_v140`
- v140 sha256:
  `9e979af3cd9932ca8e0a9c66581a2a508b09f4ad9b50884cfe076a89a7661e39`

Code change:

- Added diagnostic refiner mode `variant_pack`.
- It scores a bounded set of scale, side-offset, corner-nudge, and shape
  variants with one mean-threshold payload mismatch score.
- It avoids the scalar hamming repair's threshold sorting and iterative corner
  walk.
- v140 widened the bounded shape variants to include y-skew.

Diagnostic outputs:

- v139:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v139_variant_pack_hard_stills_20260604_codex`
- v140:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v140_variant_pack_yskew_hard_stills_20260604_codex`

Common command shape:

- `--profile cm5-universal-3000`
- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- fixed base scales:
  `100,150,200`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_UNIQUE_NEAR=1`
- runtime:
  `RAYON_NUM_THREADS=4`

v139 result:

| Mode | Still | Best Useful Time | Refined IDs | Verdict |
| --- | --- | ---: | --- | --- |
| `variant_pack` | `cap001` | `4.216-5.702 ms` | - | misses ID `25` |
| `variant_pack` | `cap002` | `4.375-5.189 ms` | `13` | misses ID `0` |
| `variant_pack` | `j3` | `4.889-5.959 ms` | `12;5;7;29` depending setting | partial, borderline |
| `variant_pack+hamming` | `cap002` | `8.959-10.799 ms` | `13;21;15;0` | recovers ID `0`, too slow |
| `variant_pack+hamming` | `cap001` | `13.631-13.791 ms` | `25` plus noise | recovers ID `25`, too slow |

v140 y-skew result:

| Still | Setting | Projection Elapsed | Refined IDs | Verdict |
| --- | --- | ---: | --- | --- |
| `cap001` | emit `30`, var `160`, side `16` | `6.458 ms` | - | still misses ID `25` |
| `cap001` | emit `30`, var `96`, side `16` | `5.913 ms` | - | still misses ID `25` |
| `cap002` | emit `19`, var `160`, side `16` | `4.844 ms` | `13` | still misses ID `0` |
| `cap002` | emit `24`, var `96`, side `24` | `4.931 ms` | `13` | still misses ID `0` |
| `j3` | emit `19`, var `96`, side `16` | `5.224 ms` | `12;5` | partial, above target |
| `j3` | emit `24`, var `160`, side `16` | `6.012 ms` | `12;29;5` | partial, above target |

Verdict:

`variant_pack` is faster than scalar hamming, but it is not robust enough. The
mean-threshold mismatch score picks some plausible variants but does not find
the cap002 ID `0` geometry or cap001 ID `25` geometry without falling back to
scalar hamming. Adding y-skew increases cost and still does not recover the hard
IDs.

Current inference:

- The missing operation is not just "more fixed geometric variants."
- The scorer needs either:
  - a better threshold/mismatch model that matches direct decode decisions, or
  - a way to rank several top variants and exact-decode only those, or
  - a genuinely vectorized version of the existing robust hamming/corner search.

For production movement, the most promising next diagnostic is top-K exact
decode after cheap packed scoring: keep the bounded variant set, sort/select the
best one to four variants by cheap score, then run exact payload decode on only
those. If that recovers cap002 ID `0` and cap001 ID `25` under budget, then the
path can be optimized further; if not, the fixed-variant family is likely a dead
end.

## v141 Packed Variant Top-K Exact Decode Diagnostic - 2026-06-04

Source:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_variant_topk_diag_20260604_codex_v141`
- sha256:
  `21374395c74cd3ddb5d6458e22cf051df7be72464288e523e870499a7d61f4fa`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v141_variant_topk_hard_stills_20260604_codex`

Code change:

- Added diagnostic mode `variant_pack_topk`.
- For each near-decoded candidate, it builds the same bounded variant set as
  `variant_pack`.
- It ranks variants with the cheap packed payload score, exact-decodes only the
  top `K`, and accepts only an exact decode matching the near ID.
- This tests whether the desired geometry is merely ranked below the top cheap
  candidate.

Common command shape:

- `--profile cm5-universal-3000`
- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- fixed base scales:
  `100,150,200`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=variant_pack_topk`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_UNIQUE_NEAR=1`
- `EIDOS_TILE_SEED_PROJECTION_FIT_VARIANT_TOPK={1,2,4,8}`
- `EIDOS_TILE_SEED_PROJECTION_FIT_VARIANT_MAX={96,160}`
- runtime:
  `RAYON_NUM_THREADS=4`

Representative result:

| Still | Setting | Projection Elapsed | Refined IDs | Verdict |
| --- | --- | ---: | --- | --- |
| `cap001` | emit `30`, var `160`, K `8` | `10.514 ms` | - | misses ID `25` |
| `cap001` | emit `30`, var `96`, K `8` | `8.482 ms` | - | misses ID `25` |
| `cap002` | emit `19`, var `96`, K `1` | `4.380 ms` | `13` | misses ID `0` |
| `cap002` | emit `24`, var `96`, K `8` | `6.395 ms` | `13` | misses ID `0` |
| `cap002` | emit `30`, var `160`, K `8` | `7.155 ms` | `13` | misses ID `0` |
| `j3` | emit `19`, var `160`, K `1` | `5.604 ms` | `12;29;5` | partial, over target |
| `j3` | emit `30`, var `160`, K `8` | `8.004 ms` | `12;29;5;7` | partial, too slow |

Verdict:

Top-K exact decode did not recover the critical hard IDs. Even with K `8` and
160 variants, cap002 stays on ID `13` and cap001 does not recover ID `25`.

This rejects the current fixed-variant family for the slow-still replacement:

- The hard geometry is not in the bounded variant set, or
- the cheap scorer ranks it too poorly even for K `8`, or
- the candidate needs an iterative/corner-coupled movement that fixed
  side/shape variants are not approximating.

Next useful direction:

- stop expanding fixed variants;
- instrument the scalar hamming success path for cap002 ID `0` and cap001 ID
  `25` to log the actual accepted corner movement sequence and final offsets;
- derive a much smaller case-specific movement basis from those successful
  trajectories;
- if the trajectories are not low-dimensional, the only viable route is to
  accelerate the scalar hamming/corner search itself with packed/SIMD sampling
  rather than replacing it with fixed variants.

## v142 Scalar Hamming Success-Path Trace - 2026-06-04

Source:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_hamming_trace_diag_20260604_codex_v142`
- sha256:
  `eaae5fc339deaa53c7d51d16a6b2f37fbbdf87119209dcf49f438a21c5487d0b`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v142_hamming_trace_success_paths_20260604_codex`

Code change:

- Added diagnostic env `EIDOS_TILE_SEED_PROJECTION_FIT_HAMMING_TRACE_CSV`.
- When scalar `hamming` refinement succeeds, it appends:
  original corners, refined corners, corner deltas, score eval count,
  scale/translate improvement count, corner improvement count, best
  scale/translate, and initial/final score.

Common command shape:

- `--profile cm5-universal-3000`
- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- fixed base scales:
  `100,150,200`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=hamming`
- `EIDOS_TILE_SEED_PROJECTION_FIT_HAMMING_TRANSLATE=12`
- `EIDOS_TILE_SEED_PROJECTION_FIT_HAMMING_CORNER_STEP=4`
- `EIDOS_TILE_SEED_PROJECTION_FIT_HAMMING_MAX_ITERS=12`
- `EIDOS_TILE_SEED_PROJECTION_FIT_HAMMING_CENTER_DIST=28`
- runtime:
  `RAYON_NUM_THREADS=4`

Projection summary:

| Still | Emit | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | ---: | ---: | ---: | --- | --- |
| `cap002` | 19 | `11.650 ms` | `9.061 ms` | `13;21;15;0` | ID `0` at rank `12`, seed `4`, scale `100` |
| `cap001` | 30 | `23.211 ms` | `20.510 ms` | `25;27;0;8` | ID `25` at rank `27`, seed `9`, scale `100` |
| `j3` | 24 | `17.499 ms` | `14.098 ms` | `13;23;26;29` | no target critical ID |

Critical movement rows:

| Still / ID | Fit ROI | Original Corners | Refined Corners | Delta | Evals | Scale/Translate Improvements | Corner Improvements | Best Scale | Best Translate | Score Before -> After |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `cap002` / `0` | `656:335:208:208` | `656:335|863:335|863:542|656:542` | `654:341|853:335|857:541|656:544` | `-2:6|-10:0|-6:-1|0:2` | 425 | 2 | 10 | 100 | `-6,0` | `2/2/103.159 -> 0/3/120.794` |
| `cap001` / `25` | `780:284:148:148` | `780:284|927:284|927:431|780:431` | `721:259|944:251|952:460|743:468` | `-59:-25|17:-33|25:29|-37:37` | 425 | 17 | 11 | 145 | `-12,0` | `2/31/83.500 -> 0/13/114.033` |
| `cap001` / `0` | `609:189:416:416` | `609:189|1024:189|1024:604|609:604` | `547:125|1070:141|1074:656|552:655` | `-62:-64|46:-48|50:52|-57:51` | 457 | 4 | 8 | 125 | `-6,0` | `2/15/73.222 -> 0/4/112.873` |

Interpretation:

- cap002 ID `0` is not a broad scale problem. It is a small asymmetric corner
  correction, but it still required 425 scalar score evaluations because the
  current search discovers it through iterative corner moves.
- cap001 ID `25` is a different class: it starts from a too-small/offset square
  and needs a large scale/translate move (`145%`, `-12,0`) plus substantial
  corner-coupled cleanup.
- The successful repairs are not described by the fixed side/shape variants
  tested in v139-v141. The movements are both ID/case dependent and
  corner-coupled.

Next useful direction:

- Build a hamming repair kernel that keeps the scalar search behavior but makes
  each score evaluation cheaper.
- The obvious target is `quad_hamming_margin_score`: every scalar candidate
  currently samples payload values, sorts thresholds, and rescans thresholds.
- A faster diagnostic should precompute the expected payload bit mask and sample
  coordinates for candidate variants, use one or a tiny fixed threshold set, and
  evaluate mismatch/margin in packed lanes. The search topology can remain the
  same initially so quality does not regress while the per-evaluation cost is
  reduced.

That violates the one-detector requirement if used directly. The next useful
production-shaped probe should generate a small fixed multi-scale candidate set
per seed or derive projection scale from local evidence, then apply the same
bounded cached-joint scorer. Filename/image-specific scale choices are only
diagnostic evidence, not a valid detector.

## Fast vs Cached Hamming Search Probe

Purpose: isolate whether the hamming repair quality can be kept while making the
per-candidate correction cheap enough for slow stills.

Source:

- fast hamming binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_fast_hamming_search_diag_20260604_codex_v143`
- fast hamming sha256:
  `ab1bccab210bf70c270d1b41c3c0afa645cde6954ee85cb5f19e73457ada7f7c`
- fast hamming output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v143_fast_hamming_search_hard_stills_20260604_codex`
- cached hamming binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_cached_hamming_search_diag_20260604_codex_v144`
- cached hamming sha256:
  `aebc9e1cca5c01b1ebc9104a1fe67bbcc98fdcb768b67313af715a3122d4d0d2`
- cached hamming output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v144_cached_hamming_search_hard_stills_20260604_codex`

Common command shape:

- `--profile cm5-universal-3000`
- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- fixed base scales:
  `100,150,200`
- seed limit:
  `96`
- emitted/refined windows:
  `cap002=19`, `cap001=30`, `j3=24`
- runtime:
  `RAYON_NUM_THREADS=4`

Fast mean-threshold hamming search:

| Still | Emit | Projection Elapsed | Fit | Decode | Refined IDs | Critical Hit |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| `cap001` | 30 | `11.225 ms` | `0.275 ms` | `8.490 ms` | `25;26;0;8` | ID `25` recovered at rank `27` |
| `cap002` | 19 | `6.374 ms` | `0.168 ms` | `3.805 ms` | `13;21;15` | misses ID `0` despite near ID `0` signal |
| `j3` | 24 | `10.275 ms` | `0.206 ms` | `5.969 ms` | `13;26` | partial |

Cached-threshold hamming search:

| Still | Emit | Projection Elapsed | Fit | Decode | Refined IDs | Critical Hit |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| `cap001` | 30 | `18.949 ms` | `0.275 ms` | `16.060 ms` | `25;27;0;5;8` | ID `25` recovered at rank `27` |
| `cap002` | 19 | `9.560 ms` | `0.168 ms` | `6.976 ms` | `13;21;15` | still misses ID `0` |
| `j3` | 24 | `14.717 ms` | `0.197 ms` | `11.302 ms` | `13;23;26` | partial |

Comparison against scalar hamming:

| Still | Scalar Hamming Decode | Fast Hamming Decode | Cached Hamming Decode | Quality Takeaway |
| --- | ---: | ---: | ---: | --- |
| `cap001` | `20.510 ms` | `8.490 ms` | `16.060 ms` | fast keeps ID `25`; cached is slower with no useful gain |
| `cap002` | `9.061 ms` | `3.805 ms` | `6.976 ms` | only scalar recovers ID `0` |
| `j3` | `14.098 ms` | `5.969 ms` | `11.302 ms` | fast is faster but loses some recovered IDs |

Interpretation:

- v144 is rejected. Caching the initial thresholds did not preserve the scalar
  hamming fix for cap002 ID `0`, and it moved the timing back toward the slow
  scalar path.
- Candidate projection/fit is not the slow part in this family:
  `0.168-0.275 ms` on these stills.
- The expensive part is robust decode/refine:
  `3.805-20.510 ms` depending on score mode and candidate count.
- The fastest quality-adjacent path remains the earlier
  `joint_side_fast_hamming` family, which is around `4-5.9 ms` on these focused
  still probes but misses cap002 ID `0`.
- cap002 ID `0` is visible as a near decode before refinement. The missing
  operation is not discovery; it is a cheap enough asymmetric corner correction
  that turns near ID `0` into exact ID `0`.

Next useful direction:

- Stop broadening fallback/refine scope. It is directly raising max latency.
- Build a targeted second-stage repair only for high-value near decodes:
  near hamming `<= 2`, expected unseen ID, and projected-board consistency.
- For cap002-class near hits, try a small asymmetric corner micro-search first
  instead of the full scalar hamming search. The successful cap002 ID `0`
  movement was only `-2:6|-10:0|-6:-1|0:2`.
- Keep the expensive scalar hamming search as a diagnostic oracle only, used to
  generate movement/score traces for designing the cheap repair kernel.

## Micro-Hamming Repair Diagnostic

Purpose: test whether cap002 ID `0` can be repaired with a bounded local
asymmetric corner search instead of the full scalar hamming search.

Source:

- micro hamming binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_micro_hamming_diag_20260604_codex_v145`
- micro hamming sha256:
  `b5a48267146fee656c00871b476f0dcf390292900644459c4de12cbec9e776d7`
- micro hamming output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v145_micro_hamming_hard_stills_20260604_codex`
- decode-gated binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_decode_gated_micro_diag_20260604_codex_v146`
- decode-gated sha256:
  `f9865a82bf352705b0db2343d3abda669d379e8ce936e35a2655c04ccdbe8cd5`
- decode-gated outputs:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v146_decode_gated_micro_hard_stills_20260604_codex`
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v146_micro_param_sweep_cap002_20260604_codex`
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v146_decode_gated_micro_iter1_hard_stills_20260604_codex`

Code change:

- Added diagnostic refine mode `micro_hamming`.
- Added diagnostic refine mode `fast_joint_micro_decode_gate`.
- Production behavior is unchanged unless
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE` explicitly selects these modes.

Common command shape:

- `--profile cm5-universal-3000`
- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- fixed base scales:
  `100,150,200`
- runtime:
  `RAYON_NUM_THREADS=4`

Initial v145 result:

| Still | Mode | Emit | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | --- | ---: | ---: | ---: | --- | --- |
| `cap002` | `micro_hamming` | 19 | `7.616 ms` | `4.911 ms` | `13;0` | ID `0` recovered at rank `12` |
| `cap002` | `joint_side_fast_hamming+micro_hamming` | 19 | `7.224 ms` | `4.667 ms` | `13;21;15;0` | ID `0` recovered at rank `12` |
| `cap001` | `micro_hamming` | 30 | `14.416 ms` | `11.722 ms` | `27;8` | misses ID `25` |
| `cap001` | `joint_side_fast_hamming+micro_hamming` | 30 | `13.695 ms` | `10.953 ms` | `27;8` | misses ID `25` |
| `j3` | `micro_hamming` | 24 | `10.823 ms` | `7.346 ms` | `12;13;23;26;29` | partial |

Control:

| Still | Mode | Emit | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | --- | ---: | ---: | ---: | --- | --- |
| `cap001` | `joint_side_fast_hamming`, search 24 | 30 | `5.785 ms` | `2.491 ms` | `25;8` | ID `25` recovered at rank `18` |
| `cap002` | `joint_side_fast_hamming`, search 24 | 19 | `3.986 ms` | `1.431 ms` | `15` | misses ID `0` |
| `j3` | `joint_side_fast_hamming`, search 24 | 24 | `5.301 ms` | `1.897 ms` | `12;23` | partial |

Decode-gated result:

| Still | Emit | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | ---: | ---: | ---: | --- | --- |
| `cap001` | 30 | `21.252 ms` | `18.566 ms` | `25;27;5;8` | ID `25` recovered |
| `cap002` | 19 | `10.007 ms` | `7.433 ms` | `13;21;15;0` | ID `0` recovered |
| `j3` | 24 | `15.566 ms` | `12.122 ms` | `12;13;23;26;29;5` | partial |

Micro parameter sweep on cap002:

| Micro Params | Emit | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | ---: | ---: | ---: | --- | --- |
| translate `6`, step `4`, iters `1` | 16 | `5.087 ms` | `2.515 ms` | `0` | ID `0` recovered |
| translate `6`, step `2`, iters `1` | 16 | `4.618 ms` | `2.035 ms` | none | misses ID `0` |
| translate `0`, step `4`, iters `2` | 16 | `5.729 ms` | `3.174 ms` | `0` | ID `0` recovered |
| translate `6`, step `4`, iters `4` | 16 | `6.051 ms` | `3.492 ms` | `0` | ID `0` recovered |

Best cheap gated setting:

| Still | Emit | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | ---: | ---: | ---: | --- | --- |
| `cap001` | 19 | `9.775 ms` | `6.987 ms` | `25;5;8` | ID `25` recovered |
| `cap002` | 16 | `6.309 ms` | `3.752 ms` | `21;15;0` | ID `0` recovered |
| `j3` | 19 | `10.355 ms` | `6.957 ms` | `12` | partial |

Interpretation:

- The cap002 ID `0` repair is real. A tiny local scalar-hamming corner search
  can recover it without the full scalar hamming sweep.
- The current implementation is still too expensive because it runs scalar
  hamming on too many near candidates. Even the smallest useful micro search
  remains above the sub-5 ms max target once applied as a frame-level fallback.
- Search ordering matters. Blindly chaining `micro_hamming` after fast-joint can
  damage cap001 by moving a usable fast-joint repair into a worse final decode.
- Decode-gating preserves quality but not latency. It proves the right control
  shape, not the final implementation.

Decision:

- v145/v146 are diagnostics only. They are not detector candidates.
- The next production-shaped work should not add another broad fallback. It
  should replace scalar hamming evaluation with a much cheaper packed repair
  score and/or add a pre-score that only invokes micro repair on the few near
  candidates whose local sample pattern actually resembles the cap002 ID `0`
  failure class.

## Near-Attempt and Fast-Micro Diagnostics

Purpose: reduce the number and cost of micro repair attempts without losing the
two key hard-still repairs:

- `cap001` ID `25`
- `cap002` ID `0`

Source:

- near-attempt binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_near_attempt_gate_diag_20260604_codex_v147`
- near-attempt sha256:
  `3c6cf657f0e5c71f0df5bec84443767115d72a4effbc1baa4f259174ec936b3c`
- near-attempt output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v147_near_attempt_gate_hard_stills_20260604_codex`
- fast-micro binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_fast_micro_diag_20260604_codex_v148`
- fast-micro sha256:
  `999756836b4c31807730a55c1014d3b360f5bd19013b3d09b4ee14ab45762066`
- fast-micro output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v148_fast_micro_hard_stills_20260604_codex`
- split-budget binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split_micro_budget_diag_20260604_codex_v149`
- split-budget sha256:
  `7daa09835e98d57c469d02e296f41b3dbd40975a05d61ec46f8e2c4b064d08ab`
- split-budget output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v149_split_micro_budget_hard_stills_20260604_codex`

Code change:

- Added diagnostic env
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MAX_PER_NEAR_ID`.
- Added diagnostic mode `micro_fast_hamming`.
- Added diagnostic mode `fast_joint_fast_micro_decode_gate`.
- Added diagnostic env
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MAX_MICRO_PER_NEAR_ID`.
- Production behavior is unchanged unless these diagnostic modes/envs are used.

Common command shape:

- `--profile cm5-universal-3000`
- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- fixed base scales:
  `100,150,200`
- runtime:
  `RAYON_NUM_THREADS=4`

Near-attempt result:

| Still | Params | Emit | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | --- | ---: | ---: | ---: | --- | --- |
| `cap001` | near max `2`, scalar micro iter1 | 19 | `8.980 ms` | `6.254 ms` | `25` | ID `25` recovered |
| `cap002` | near max `2`, scalar micro iter1 | 16 | `5.977 ms` | `3.382 ms` | `21;15;0` | ID `0` recovered |
| `j3` | near max `2`, scalar micro iter1 | 19 | `8.250 ms` | `4.811 ms` | `12` | partial |

Fast-micro result:

| Still | Mode | Emit | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | --- | ---: | ---: | ---: | --- | --- |
| `cap002` | `micro_fast_hamming` | 16 | `4.173 ms` | `1.650 ms` | `21` | misses ID `0` |
| `cap002` | `fast_joint_fast_micro_decode_gate`, near max `1` | 16 | `4.463 ms` | `1.942 ms` | `21;0` | ID `0` recovered |
| `cap001` | `fast_joint_fast_micro_decode_gate`, near max `2` | 19 | `6.419 ms` | `3.793 ms` | `25` | ID `25` recovered |
| `j3` | `fast_joint_fast_micro_decode_gate`, near max `2` | 19 | `6.303 ms` | `2.991 ms` | `12` | partial |

Split fast/micro budget result:

| Still | Params | Emit | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | --- | ---: | ---: | ---: | --- | --- |
| `cap001` | near max `2`, micro max `1` | 19 | `5.523 ms` | `2.921 ms` | `25` | ID `25` recovered |
| `cap002` | near max `2`, micro max `1` | 16 | `4.666 ms` | `2.127 ms` | `21;15;0` | ID `0` recovered |
| `j3` | near max `2`, micro max `1` | 19 | `5.792 ms` | `2.450 ms` | `12` | partial |

Important controls:

| Still | Mode | Emit | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | --- | ---: | ---: | ---: | --- | --- |
| `cap001` | `joint_side_fast_hamming`, near max `2` | 19 | `4.023 ms` | `1.444 ms` | `25` | ID `25` recovered |
| `cap002` | `joint_side_fast_hamming`, near max `2` | 16 | `3.747 ms` | `1.180 ms` | `15` | misses ID `0` |

Interpretation:

- cap001 ID `25` is a fast-joint problem, not a micro problem. The cheapest
  successful cap001 repair in this family is `4.023 ms`.
- cap002 ID `0` needs the micro repair. The cheapest successful cap002 repair
  in this family is `4.463-4.666 ms`.
- Running micro as part of every candidate refine remains too expensive. Even
  with split budgets, cap001 is still just above the sub-5 ms target because it
  pays unnecessary micro attempts before the later successful fast-joint
  candidate.

Next useful direction:

- Convert this from a one-pass candidate loop into a two-stage bounded diagnostic:
  first run fast-joint over the candidate budget, collect exact refined near IDs,
  then run micro only for near IDs that still have no exact fast-joint result.
- This should keep cap001 on the `4.023 ms` fast-joint path while still allowing
  cap002 ID `0` to use the `4.463 ms` fast-micro repair.
- If the two-stage diagnostic works, the production-shaped version still needs
  full still-suite and robot-video validation before it can replace weak rescue.

## Two-Stage Fast-Joint / Fast-Micro Diagnostic

Purpose: validate the scheduling hypothesis from v149:

1. Run fast-joint repair first over the bounded candidate set.
2. Record near IDs that decoded exactly after fast-joint.
3. Run fast-micro repair only for near IDs still unresolved.

Source:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_two_stage_fast_micro_diag_20260604_codex_v150`
- sha256:
  `2cd53b2b27fd9c34c7bb62b40aa8d6d859e540180e62a3f84221fff29272aec6`
- focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v150_two_stage_fast_micro_hard_stills_20260604_codex`
- slow-still sweep output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v150_two_stage_fast_micro_slow_still_sweep_20260604_codex`

Code change:

- Added diagnostic mode `two_stage_fast_joint_fast_micro`.
- This mode is only used by the projection-fit CSV diagnostic path.
- Production behavior is unchanged unless
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=two_stage_fast_joint_fast_micro`
  is explicitly set.

Common command shape:

- `--profile cm5-universal-3000`
- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- fixed base scales:
  `100,150,200`
- near attempt budget:
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MAX_PER_NEAR_ID=2`
- micro attempt budget:
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MAX_MICRO_PER_NEAR_ID=1`
- runtime:
  `RAYON_NUM_THREADS=4`

Focused hard-still result:

| Still | Emit | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | ---: | ---: | ---: | --- | --- |
| `cap001` | 19 | `4.798 ms` | `2.228 ms` | `25` | ID `25` recovered |
| `cap002` | 16 | `4.056 ms` | `1.535 ms` | `21;15;0` | ID `0` recovered |
| `j3` | 19 | `5.457 ms` | `2.007 ms` | `12` | partial |

Uniform slow-still sweep:

| Still | Emit 16 | Emit 19 | Refined IDs at Emit 19 |
| --- | ---: | ---: | --- |
| `cap001` | `4.641 ms`, 0 refined | `4.907 ms`, 1 refined | `25` |
| `cap002` | `4.125 ms`, 3 refined | `5.991 ms`, 3 refined | `21;15;0` |
| `cap010` | `4.060 ms`, 1 refined | `4.221 ms`, 1 refined | `8` |
| `cap016` | `3.851 ms`, 0 refined | `3.966 ms`, 0 refined | none |
| `cap021` | `4.101 ms`, 0 refined | `4.394 ms`, 0 refined | none |
| `c3` | `4.437 ms`, 1 refined | `4.775 ms`, 1 refined | `18` |
| `j3` | `4.954 ms`, 0 refined | `5.196 ms`, 1 refined | `12` |
| `j4` | `5.075 ms`, 1 refined | `6.013 ms`, 1 refined | `13` |
| `m2` | `2.742 ms`, 1 refined | `3.172 ms`, 1 refined | `8` |

Interpretation:

- The scheduling hypothesis is validated on the two key focused failures:
  cap001 ID `25` and cap002 ID `0` both recover under 5 ms when allowed the
  smallest candidate budget that reaches their useful candidates.
- The diagnostic is still not production-ready:
  uniform emit16 misses cap001 ID `25`, while uniform emit19 pushes cap002 and
  j4 over 5 ms.
- The remaining problem is candidate ranking/budget, not the local repair
  kernel alone. cap001 needs the rank-18 candidate; cap002 is already solved at
  rank 12; j4 remains a separate fragmented-case class.

Next useful direction:

- Improve candidate ordering or early stopping so cap001's useful candidate is
  reached without forcing every still into a 19-candidate budget.
- Keep two-stage repair as the diagnostic replacement direction for broad weak
  trace, but do not promote it until it is run as one profile on robot video and
  the full still suite with worst-case timings and corner review.

## Scale-First Candidate Re-Rank Diagnostic

Purpose: fix the candidate budget problem found in v150. The useful candidates
were often the base-scale candidate of a later seed:

- `cap001` ID `25`: old rank `18`, seed `6`, scale `100`
- `cap002` ID `0`: old rank `12`, seed `4`, scale `100`

The old order emitted all scales for one seed before moving to the next seed.
This diagnostic generates a larger candidate pool, sorts base-scale candidates
first across seeds, then truncates back to the normal emit budget.

Source:

- scale-first binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_scale_first_rerank_diag_20260604_codex_v151`
- scale-first sha256:
  `45950af5cbc68b9529591af71f07d537d4fddae9e0aa73e9be450b4bfaf6946f`
- scale-first output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v151_scale_first_rerank_twostage_slow_stills_20260604_codex`
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v151_scale_first_pool_sweep_20260604_codex`
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v151_scale_first_pool21_emit12_slow_stills_20260604_codex`
- fast-resolved-skip binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_fast_resolved_skip_diag_20260604_codex_v152`
- fast-resolved-skip sha256:
  `2fd6a6cc675174b91de66abaa34a45d0eb5af7c6584b1dcd028be5c7bc884c94`
- fast-resolved-skip output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v152_fast_resolved_skip_pool21_emit12_slow_stills_20260604_codex`

Code change:

- Added diagnostic env `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_FIRST_RERANK`.
- Added diagnostic env `EIDOS_TILE_SEED_PROJECTION_FIT_POOL_LIMIT`.
- Added a two-stage skip: if a near ID already produced an exact detection in
  the fast-joint pass, the micro pass skips other candidates with that near ID.
- Production behavior is unchanged unless these diagnostic envs/modes are used.

Common command shape:

- `--profile cm5-universal-3000`
- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=two_stage_fast_joint_fast_micro`
- `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_FIRST_RERANK=1`
- fixed base scales:
  `100,150,200`
- near attempt budget:
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MAX_PER_NEAR_ID=2`
- micro attempt budget:
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MAX_MICRO_PER_NEAR_ID=1`
- runtime:
  `RAYON_NUM_THREADS=4`

Scale-first result with pool `48`:

| Still | Emit | Projection Elapsed | Refined IDs | Critical Hit |
| --- | ---: | ---: | --- | --- |
| `cap001` | 12 | `5.056 ms` | `25` | ID `25` moved to rank `6` |
| `cap002` | 12 | `4.630 ms` | `0` | ID `0` moved to rank `4` |
| `j3` | 12 | `5.194 ms` | `7` | partial |
| `j4` | 12 | `4.576 ms` | none | misses fragmented case |

Pool sweep at emit `12`:

| Pool | `cap001` | `cap002` | `j3` | `j4` |
| ---: | ---: | ---: | ---: | ---: |
| 21 | `4.349 ms`, ID `25` | `3.845 ms`, ID `0` | `4.939 ms`, none | `4.430 ms`, none |
| 24 | `4.312 ms`, ID `25` | `4.756 ms`, ID `0` | `5.008 ms`, none | `4.584 ms`, none |
| 30 | `4.292 ms`, ID `25` | `3.767 ms`, ID `0` | `9.322 ms`, ID `7` | `4.412 ms`, none |
| 36 | `4.284 ms`, ID `25` | `4.039 ms`, ID `0` | `4.956 ms`, ID `7` | `4.754 ms`, none |

v152 uniform slow-subset result, pool `21`, emit `12`:

| Still | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | ---: | ---: | --- | --- |
| `cap001` | `4.702 ms` | `2.079 ms` | `25` | ID `25` recovered |
| `cap002` | `4.083 ms` | `1.520 ms` | `21;15;0` | ID `0` recovered |
| `cap010` | `4.351 ms` | `1.662 ms` | `8` | partial |
| `cap016` | `4.187 ms` | `1.556 ms` | none | miss |
| `cap021` | `4.014 ms` | `1.158 ms` | none | miss |
| `c3` | `4.112 ms` | `1.602 ms` | none | miss |
| `j3` | `4.910 ms` | `1.543 ms` | none | miss |
| `j4` | `4.450 ms` | `1.055 ms` | none | miss |
| `m2` | `3.171 ms` | `1.802 ms` | `8` | partial |

Interpretation:

- Scale-first ranking plus two-stage repair is the first uniform slow-subset
  diagnostic that keeps all tested slow stills under 5 ms while recovering the
  two targeted hard failures: cap001 ID `25` and cap002 ID `0`.
- This is still not acceptable as a detector replacement. It recovers only a
  small subset of IDs on most stills and misses the fragmented classes.
- The remaining quality gap is no longer the same weak-rescue full-frame trace
  problem. The next failure class is candidate evidence/ranking coverage:
  the bounded candidate set is fast, but it does not yet produce enough accurate
  recoveries across all slow still classes.

Decision:

- v151/v152 are diagnostics only.
- The repair/ranking direction is worth deeper work because it moves the hard
  cap001/cap002 class under 5 ms.
- It cannot be promoted until it is integrated as one detector profile and
  validated on the full still suite plus robot video with corner review.

### 2026-06-04 v153/v154 scale-order and bucketed-rank diagnostics

Purpose:

- Test whether the bounded projection-fit replacement for weak rescue is losing
  dim/fragmented stills because candidate ordering hides useful scale-200
  evidence behind scale-100 candidates.
- Keep the work diagnostic-only and bounded: no broad weak rescue, no filename
  checks, no board prediction.

v153 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_scale_order_diag_20260604_codex_v153`
- SHA:
  `615c5a843488bc3df0b7457b24e1b16d414f4444ffaf91f36a0147e84c9f43c9`

v154 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_bucketed_scale_diag_20260604_codex_v154`
- SHA:
  `707db9401c03f7fc70628830d6f84c6f56ad23cc6e6732f4e5a5e82c042c1146`

Code changes:

- Added diagnostic env `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_ORDER_X100`.
- Added diagnostic env `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_SEED_BUCKET`.
- Production behavior remains unchanged unless the diagnostic projection-fit envs
  are set.

Common command shape:

- `--profile cm5-universal-3000`
- `--disable-weak-rescue`
- `--sampled-tag-tile-seed-rois`
- `--sampled-tag-tile-seed-direct-rois`
- `--sampled-tag-tile-seed-direct-grid-rois`
- `--sampled-tag-max-rois 64`
- `--sampled-tag-max-tile-seeds 192`
- `--sampled-tag-min-side 44`
- `--sampled-tag-max-side 220`
- `--sampled-tag-roi-pad-x100 40`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=two_stage_fast_joint_fast_micro`
- `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_FIRST_RERANK=1`
- `EIDOS_TILE_SEED_PROJECTION_FIT_POOL_LIMIT=21`
- `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_SCALES_X100=100,150,200`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MAX_PER_NEAR_ID=2`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MAX_MICRO_PER_NEAR_ID=1`
- `RAYON_NUM_THREADS=4`

v153 scale-order slow-subset outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v153_scale_order_twostage_slow_stills_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v153_j3_budget_sweep_20260604_codex`

Scale order `100,200,150`, pool `21`, emit `12`:

| Still | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | ---: | ---: | --- | --- |
| `cap001` | `4.361 ms` | `1.704 ms` | `25;8` | ID `25` recovered |
| `cap002` | `3.699 ms` | `1.152 ms` | `0` | ID `0` recovered |
| `c3` | `4.312 ms` | `1.813 ms` | `18` | ID `18` recovered |
| `j3` | `4.878 ms` | `1.373 ms` | none | miss |
| `j4` | `4.898 ms` | `1.450 ms` | `13` | ID `13` recovered |

Scale order `200,100,150`, pool `21`, emit `12`:

| Still | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | ---: | ---: | --- | --- |
| `cap001` | `4.476 ms` | `1.762 ms` | `8` | loses ID `25` |
| `cap002` | `4.022 ms` | `1.466 ms` | `0` | ID `0` recovered |
| `c3` | `4.258 ms` | `1.753 ms` | `18` | ID `18` recovered |
| `j3` | `4.640 ms` | `1.270 ms` | `12` | ID `12` recovered |
| `j4` | `5.014 ms` | `1.619 ms` | `13;26;5` | ID `13`, but over 5 ms |

J3 targeted budget result:

- With order `100,200,150`, the useful J3 candidate is scale `200`,
  seed `5`, rank `12`. It appears at emit `16` and costs about
  `5.057 ms`.
- With order `200,100,150`, the same candidate moves to rank `5` and
  recovers ID `12` at `4.531 ms`.
- Pure scale ordering is therefore too blunt: scale `200` first helps J3 but
  harms cap001 and can push J4 over the budget.

v154 bucketed-rank output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v154_bucketed_scale_slow_stills_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v154_bucket8_emit13_slow_stills_20260604_codex`

Best v154 diagnostic found so far:

- `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_ORDER_X100=100,200,150`
- `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_SEED_BUCKET=8`
- `EIDOS_TILE_SEED_PROJECTION_FIT_EMIT_LIMIT=13`
- `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_LIMIT=13`

Slow-subset result:

| Still | Projection Elapsed | Decode | Refined IDs | Critical Hit |
| --- | ---: | ---: | --- | --- |
| `cap001` | `4.199 ms` | `1.558 ms` | `25;8` | ID `25` recovered |
| `cap002` | `3.865 ms` | `1.306 ms` | `0` | ID `0` recovered |
| `cap010` | `3.944 ms` | `1.244 ms` | `8` | partial |
| `cap016` | `3.638 ms` | `1.104 ms` | none | miss |
| `cap021` | `3.908 ms` | `1.232 ms` | none | miss |
| `c3` | `4.297 ms` | `1.727 ms` | `18` | ID `18` recovered |
| `j3` | `4.741 ms` | `1.388 ms` | `12` | ID `12` recovered |
| `j4` | `4.898 ms` | `1.500 ms` | `13` | ID `13` recovered |
| `m2` | `2.712 ms` | `1.447 ms` | `8` | partial |

Interpretation:

- This is the strongest replacement-path diagnostic so far. It recovers the
  hard cap001/cap002 targets and also recovers scale-200 fragmented cases
  `c3`, `j3`, and `j4`, while keeping this slow-still subset under 5 ms.
- It is still not a production detector result. The output remains sparse on
  `cap010`, `cap016`, `cap021`, and `m2`, and has not been validated on the
  full still suite, robot video, or corner overlays.
- The result does show that the bad tail is not inherent to the evidence
  source. A bounded candidate ranking plus fast two-stage refinement can replace
  the broad weak-rescue tail for several dim/fragmented cases.

Next decision:

- Promote the v154 bucketed-rank settings only after a full detector-profile
  run validates video detections, full still timing, full still quality, and
  corner overlays.
- The next failure class is remaining sparse quality on partial/fragmented stills
  after bounded ranking, not unbounded rescue speed.

### 2026-06-04 v155 actual add-rescue diagnostic

Purpose:

- Convert the v154 CSV-only projection-fit evidence into actual detector output.
- Avoid the v154 full-gate mistake where sampled tile-seed ROIs were appended to
  the main contour workload on every frame.
- Run projection-fit as an add-only rescue after the normal decode and before the
  old weak-rescue block, gated by the same image-derived weak-rescue trigger.

Code changes:

- Added diagnostic env `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE`.
- Added helper `append_tile_seed_projection_fit_rescue_detections`.
- The helper synthesizes tile-seed settings internally, so the detector does not
  need global `--sampled-tag-tile-seed-*` ROI flags for this path.
- Added explicit `testing/cm5_universal_gate.sh --detector-env KEY=VALUE`.
- Added explicit `testing/cm5_universal_gate.sh --allow-diagnostic`, which
  records `require_production_comparable=0` instead of pretending diagnostic envs
  are production-comparable.

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_add_rescue_diag_20260604_codex_v155`
- SHA:
  `5ab772b717392fed08eeffb93bac7eec02ea78473b34c7c3978cc165b68fd3c2`

Focused slow-still output:

- add-rescue:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v155_projection_add_rescue_slow_stills_20260604_codex`
- no-add/no-weak baseline:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v155_no_add_no_weak_slow_stills_20260604_codex`

Focused actual detector output, weak rescue disabled:

| Still | No-add Time | No-add IDs | Add-rescue Time | Add-rescue IDs |
| --- | ---: | --- | ---: | --- |
| `cap001` | `2.904 ms` | `17;21` | `7.079 ms` | `8;17;21;25` |
| `cap002` | `2.773 ms` | `22;26;27;28` | `6.576 ms` | `0;22;26;27;28` |
| `c3` | `2.443 ms` | `3;4` | `6.470 ms` | `3;4;18` |
| `j3` | `3.746 ms` | `26;27` | `8.363 ms` | `12;26;27` |
| `j4` | `4.245 ms` | `8;9;11` | `9.595 ms` | `8;9;11;13` |
| `m2` | `1.541 ms` | `4;9;14;18;19;23;24;28` | `3.997 ms` | `4;8;9;14;18;19;23;24;28` |

Interpretation:

- v155 proves the projection-fit path can add real detector outputs, not just CSV
  evidence.
- It recovers the same critical IDs observed in v154 diagnostics: cap001 ID `25`,
  cap002 ID `0`, c3 ID `18`, j3 ID `12`, j4 ID `13`, and m2 ID `8`.
- The cost is still too high as currently wired: add-rescue adds roughly
  `2.5-5.3 ms` on the focused slow stills because it runs after the normal
  detector rather than replacing enough work.

Full diagnostic gate:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v155_projection_add_rescue_full_20260604_codex`
- command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue`
- env:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_FIRST_RERANK=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_POOL_LIMIT=21`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_ORDER_X100=100,200,150`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_SEED_BUCKET=8`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_EMIT_LIMIT=13`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_LIMIT=13`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=two_stage_fast_joint_fast_micro`
- manifest:
  `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest_audited_bounds_explicit_ids_v2_20260604_codex.csv`
- robot dataset:
  `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`

Full-gate result:

| Scope | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| combined | `9.262 ms` | `2.844 ms` | `36.029 ms` | `37.007 ms` | `38.649 ms` |
| robot | `9.395 ms` | `2.833 ms` | `36.076 ms` | `37.044 ms` | `38.649 ms` |
| stills | `5.270 ms` | `5.761 ms` | `8.322 ms` | `9.336 ms` | `9.336 ms` |

Quality:

- robot detections: `2999`, below the `3000` gate by one detection.
- still quality: `1 OK / 67 LOW`.
- still detections remain sparse; this path is not a replacement detector.

Decision:

- v155 is rejected as a full-profile replacement.
- The integration bug is now understood:
  - v154 was only CSV evidence, not detector output.
  - v155 is detector output, but it runs after the normal detector and still
    costs too much.
  - On robot video, the weak-rescue trigger fires on many low-detection
    AprilTag36h11 frames and projection-fit decode/refine creates a massive
    robot tail.
- The next viable direction is not global sampled ROIs and not always-on
  projection-fit. It needs either:
  - a dictionary/image-evidence gate that does not run this 16h5-focused rescue
    on robot 36h11 frames, and
  - a cheaper replacement point that skips old weak-rescue work when projection
    fit has already produced useful new IDs, or
  - a much cheaper candidate/decode pass before refinement.

### 2026-06-04 v156 dictionary-gated add-rescue diagnostic

Purpose:

- Remove the v155 robot-video tail caused by running the 16h5 projection-fit
  rescue on the robot `apriltag36h11` video.
- Keep the same actual add-rescue output path for `apriltag16h5` stills.

Code change:

- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE` now runs only for
  `AprilTag16h5` unless
  `EIDOS_TILE_SEED_PROJECTION_FIT_ALLOW_ANY_DICTIONARY` is set.
- This is a dictionary-family diagnostic guard, not a filename, board-layout, or
  dataset-specific rule.

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_add_rescue_dictgate_diag_20260604_codex_v156`
- SHA:
  `15551a9548d43dcfddd71f25ef64af7b74529611f6d7c6dff03167f12f647933`

Full diagnostic gate:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v156_projection_add_rescue_dictgate_full_20260604_codex`
- command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue`
- manifest:
  `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest_audited_bounds_explicit_ids_v2_20260604_codex.csv`
- robot dataset:
  `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- env:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_FIRST_RERANK=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_POOL_LIMIT=21`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_ORDER_X100=100,200,150`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_SEED_BUCKET=8`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_EMIT_LIMIT=13`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_LIMIT=13`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=two_stage_fast_joint_fast_micro`

Full-gate result:

| Scope | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2.888 ms` | `2.776 ms` | `3.307 ms` | `6.462 ms` | `9.922 ms` |
| robot | `2.809 ms` | `2.769 ms` | `3.117 ms` | `3.736 ms` | `9.061 ms` |
| stills | `5.275 ms` | `5.697 ms` | `8.910 ms` | `9.922 ms` | `9.922 ms` |

Quality:

- robot detections: `2999`.
- still quality: `1 OK / 67 LOW`.

Comparison to v155:

| Metric | v155 | v156 |
| --- | ---: | ---: |
| robot avg | `9.395 ms` | `2.809 ms` |
| robot P50 | `2.833 ms` | `2.769 ms` |
| robot P95 | `36.076 ms` | `3.117 ms` |
| robot max | `38.649 ms` | `9.061 ms` |
| still avg | `5.270 ms` | `5.275 ms` |
| still P95 | `8.322 ms` | `8.910 ms` |
| still max | `9.336 ms` | `9.922 ms` |

Interpretation:

- The dictionary guard fixes the major v155 robot contamination. The robot tail
  from projection-fit is gone when the rescue is not allowed on `apriltag36h11`.
- The still-side result is essentially unchanged: the projection-fit add-rescue
  remains too sparse and too slow as a full still replacement.
- The next failure class is no longer robot spillover. It is the 16h5 still path:
  candidate generation/refinement adds only a few IDs while costing several
  milliseconds.

Decision:

- v156 is rejected as a production detector.
- Carry forward the dictionary guard for diagnostics because it makes full-gate
  runs honest.
- Do not spend more time on global projection-fit add-rescue. The next useful
  work must either:
  - reduce the candidate/refine work by a large factor, or
  - make projection-fit replace old weak-rescue only for specific missing-ID
    classes where it demonstrably avoids more expensive trace work, or
  - improve candidate evidence so the same bounded budget recovers many more
    IDs instead of one or two.

### 2026-06-04 v157/v158 count-window add-rescue diagnostics

Purpose:

- Test whether v156 still cost is mostly wasted on frames where projection-fit
  add-rescue contributes no useful IDs.
- Gate add-rescue by normal-path detection count instead of running it on every
  weak-rescue-triggered `AprilTag16h5` frame.

v157 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_add_rescue_countgate_diag_20260604_codex_v157`
- SHA:
  `67ef1a7fad3a2c22f2f02d97ae0b1b745e97574ec61f3da56df37c3ef9f64a81`

v158 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_add_rescue_countwindow_diag_20260604_codex_v158`
- SHA:
  `663ca8c2134816bad52f2992bebe73c9611f1fb55bf73dc020e4c012756a0aac`

Code changes:

- v157 added `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_EXISTING`.
- v158 added `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MIN_EXISTING`.
- These are diagnostic trigger gates based on normal detector evidence count,
  not filenames, layouts, or still-set identity.

Budget sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v156_budget_sweep_add_rescue_hard_stills_20260604_codex`

Result:

- Cutting from `seed96/pool21/emit13` to `seed48/pool12/emit8` barely reduced
  actual detector totals on the hard stills.
- The smaller budget lost useful recoveries:
  - cap001 ID `25` was lost.
  - cap002 ID `0` required at least the `s64/p15/e10` setting.
  - j3 ID `12` required the `s64/p18/e12/b8` class or larger.
- Therefore the cost is not only the final few emitted candidates; much of the
  marginal cost is fixed setup plus the two-stage decode/refine path.

Focused count-gate result:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v157_countgate_add_rescue_hard_stills_20260604_codex`

| Setting | Effect |
| --- | --- |
| `MAX_EXISTING=4` | Preserves cap001/cap002/c3/j3/j4 recoveries, skips cap010/cap021/m2 rescue work. |
| `MAX_EXISTING=8` | Also recovers m2 ID `8`, but spends rescue on more moderate-count stills. |

Focused examples, `MAX_EXISTING=4`:

| Still | Time | IDs |
| --- | ---: | --- |
| `cap001` | `6.960 ms` | `8;17;21;25` |
| `cap002` | `6.695 ms` | `0;22;26;27;28` |
| `c3` | `6.519 ms` | `3;4;18` |
| `j3` | `8.599 ms` | `12;26;27` |
| `j4` | `8.910 ms` | `8;9;11;13` |
| `cap010` | `2.601 ms` | rescue skipped |
| `cap021` | `2.617 ms` | rescue skipped |
| `m2` | `1.515 ms` | rescue skipped |

v157 full gate:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v157_projection_add_rescue_countgate4_full_20260604_codex`
- command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue`
- env:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_EXISTING=4`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_FIRST_RERANK=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_POOL_LIMIT=21`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_ORDER_X100=100,200,150`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_SEED_BUCKET=8`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_EMIT_LIMIT=13`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_LIMIT=13`

| Scope | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2.899 ms` | `2.789 ms` | `3.408 ms` | `6.401 ms` | `12.456 ms` |
| robot | `2.835 ms` | `2.786 ms` | `3.229 ms` | `3.979 ms` | `7.268 ms` |
| stills | `4.822 ms` | `3.899 ms` | `8.726 ms` | `12.456 ms` | `12.456 ms` |

v158 full gate:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v158_projection_add_rescue_countwindow2_4_full_20260604_codex`
- command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue`
- env:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MIN_EXISTING=2`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_EXISTING=4`,
  plus the same v157 projection-fit settings.

| Scope | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2.826 ms` | `2.767 ms` | `3.209 ms` | `5.696 ms` | `11.005 ms` |
| robot | `2.819 ms` | `2.772 ms` | `3.182 ms` | `3.916 ms` | `7.634 ms` |
| stills | `3.029 ms` | `2.163 ms` | `8.746 ms` | `11.005 ms` | `11.005 ms` |

Quality:

- v157 robot detections: `2999`; still quality: `1 OK / 67 LOW`.
- v158 robot detections: `2999`; still quality: `1 OK / 67 LOW`.

Interpretation:

- Count-window gating is useful. v158 cuts still avg from v156 `5.275 ms` to
  `3.029 ms` and still P50 from `5.697 ms` to `2.163 ms`.
- It does not solve the target. P95/max are still dominated by the frames where
  projection-fit runs: `cap001`, `j3`, `j4`, and the `c*` partial-evidence
  cases.
- Quality remains far below target. Projection-fit add-rescue is recovering a
  few specific IDs, not enough of the board-like still suite.

Decision:

- v158 is rejected as a production detector.
- Carry forward the idea that projection-fit needs existing normal-path evidence
  to be worth running.
- The next failure class is now sharper:
  - `0-1` detection stills need a different evidence source; projection-fit
    repair is not useful there.
  - `2-4` detection stills can gain one useful ID, but the current refine path is
    still too slow for the added quality.
  - To move the goal, the next work must either make the `2-4` repair much
    cheaper or replace it with a better preprocessing/evidence path that recovers
    many more IDs per run.

### 2026-06-05 v159/v160 add-rescue timing and skip-existing test

Purpose:

- Attribute the remaining projection-fit add-rescue cost directly.
- Test whether skipping refinement for near IDs already present in existing
  detections can remove zero-add work without losing true recoveries.

v159 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_add_rescue_timing_diag_20260605_codex_v159`
- SHA: `ca9060ab1638c5a0fc400f094f04be39127b2b751d983f3d02fa42d8cc6040a7`

v160 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_add_rescue_skip_existing_diag_20260605_codex_v160`
- SHA: `44b7eb8d1038138172f8d0490871901f36a12c69237f2d3af06ddf4d2aad4d72`

Focused outputs:

- v159:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v159_add_rescue_timing_worst_stills_20260605_codex`
- v160:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v160_add_rescue_skip_existing_timing_worst_stills_20260605_codex`

Command shape:

- `--dictionary apriltag16h5 --profile cm5-universal-3000 --disable-weak-rescue --total-only --total-deep-stage-timing`
- env:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MIN_EXISTING=2`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_EXISTING=4`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TIMING_CSV=<per-label csv>`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_FIRST_RERANK=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_POOL_LIMIT=21`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_ORDER_X100=100,200,150`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_SEED_BUCKET=8`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SEED_LIMIT=96`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_EMIT_LIMIT=13`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_LIMIT=13`

Focused comparison:

| Still | v159 total | v159 add-rescue | v159 IDs | v160 total | v160 add-rescue | v160 IDs |
| --- | ---: | ---: | --- | ---: | ---: | --- |
| `cap001` | `7.050 ms` | `3.971 ms` | `8;17;21;25` | `7.326 ms` | `4.312 ms` | `8;17;21` |
| `cap002` | `6.438 ms` | `3.604 ms` | `0;22;26;27;28` | `7.766 ms` | `4.656 ms` | `15;22;26;27;28` |
| `c1` | `7.628 ms` | `5.151 ms` | `3;8` | `6.631 ms` | `4.199 ms` | `3;5;8` |
| `c2` | `6.559 ms` | `4.052 ms` | `3;8` | `7.766 ms` | `5.277 ms` | `3;8` |
| `c3` | `6.571 ms` | `4.049 ms` | `3;4;18` | `7.472 ms` | `4.550 ms` | `3;4` |
| `j1` | `8.387 ms` | `4.655 ms` | `1;3` | `8.876 ms` | `5.142 ms` | `1;3` |
| `j3` | `8.561 ms` | `4.545 ms` | `12;26;27` | `8.834 ms` | `5.029 ms` | `7;8;26;27` |
| `j4` | `9.037 ms` | `4.626 ms` | `8;9;11;13` | `9.832 ms` | `5.301 ms` | `8;9;11` |

Interpretation:

- The add-rescue block itself costs about `3.6-5.2 ms` in v159 on these
  focused slow stills.
- The skip-existing optimization is not valid. It usually increases elapsed
  time and damages IDs/corners indirectly by changing which refined candidates
  survive:
  - `cap001` loses ID `25`.
  - `cap002` loses ID `0` and adds ID `15`.
  - `c3` loses ID `18`.
  - `j4` loses ID `13`.
  - `j3` changes from `12;26;27` to `7;8;26;27`.

Decision:

- v160 is rejected.
- The skip-existing pre-refine blocks were removed from the local source after
  this measurement.
- Keep the v159 timing CSV instrumentation because it cleanly proves where the
  projection-fit cost sits.
- Do not spend more time on near-ID duplicate skipping as a speed strategy for
  this path. The faster direction is to reduce candidate generation/refinement
  work before exact corner refinement, or replace the dim evidence source.

### 2026-06-05 v161 preprocessing sweep on worst stills

Purpose:

- Test whether global histogram equalization, min/max stretch, or CLAHE can
  make the normal detector path see more dim-tag evidence cheaply enough to
  replace weak rescue.

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_timing_no_skip_diag_20260605_codex_v161`
- SHA: `ca9060ab1638c5a0fc400f094f04be39127b2b751d983f3d02fa42d8cc6040a7`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v161_preprocess_sweep_worst_stills_disable_weak_20260605_codex`

Command shape:

- `--dictionary apriltag16h5 --profile cm5-universal-3000 --disable-weak-rescue --total-only --total-deep-stage-timing`
- swept `--luma-preprocess`: `none`, `equalize`, `minmax-stretch`,
  `clahe`, `clahe64-16-clip75`

Focused aggregate:

| Preprocess | Avg | Max | Detections across 8 stills |
| --- | ---: | ---: | ---: |
| `none` | `3.142 ms` | `4.288 ms` | 19 |
| `equalize` | `6.551 ms` | `11.086 ms` | 15 |
| `minmax-stretch` | `9.297 ms` | `12.714 ms` | 19 |
| `clahe` | `7.660 ms` | `9.762 ms` | 14 |
| `clahe64-16-clip75` | `7.673 ms` | `13.234 ms` | 24 |

Per-still IDs:

| Preprocess | `cap001` | `cap002` | `c1` | `c2` | `c3` | `j1` | `j3` | `j4` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `none` | `17;21` | `22;26;27;28` | `3;8` | `3;8` | `3;4` | `1;3` | `26;27` | `8;9;11` |
| `equalize` | `17` | `22;27;28` | none | `7` | `3;7` | `1;3;20;25;26;28` | `26;27` | none |
| `minmax-stretch` | `17;21` | `22;26;27;28` | `3;8` | `3;8` | `3;4` | `1;3` | `26;27` | `8;9;11` |
| `clahe` | `26` | `22;27` | `2` | none | none | `0;1;3;6;8` | `26;27` | `9;10;11` |
| `clahe64-16-clip75` | `21;26` | `22;27;28` | `3;4;8;13` | `3;8;9` | `3;4;8` | `1;3` | `26;27` | `8;9;10;11;19` |

Interpretation:

- CLAHE is not a cheap universal replacement in the current implementation.
  Both CLAHE variants push focused-still max well above the `5 ms` target before
  any weak-rescue work.
- `clahe64-16-clip75` does expose extra fast-path candidates, but it also
  changes the ID set substantially and costs roughly `2.4x` the no-preprocess
  path on this focused set.
- Global equalization and min/max stretch are not useful here. Equalization
  loses detections; min/max stretch keeps the same IDs as `none` but triples
  average time.

Decision:

- Do not turn on full-frame histogram/CLAHE preprocessing as a production path.
- Carry forward only the evidence that local contrast normalization can reveal
  extra candidates. Any next attempt must be ROI/tile-local, gated, and fused
  with mask/candidate generation so it does not add a full-frame preprocessing
  pass.

### 2026-06-05 v162-v167 sparse low-res blackhat local-contrast ROI diagnostics

Purpose:

- Follow up on the CLAHE result by testing whether a cheap local-contrast ROI
  source can feed the existing normal quad/decode path without broad weak
  rescue.
- Keep weak rescue disabled so the measurement isolates the local-contrast
  source.

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_timing_no_skip_diag_20260605_codex_v161`
- SHA: `ca9060ab1638c5a0fc400f094f04be39127b2b751d983f3d02fa42d8cc6040a7`

Common command shape:

- `--dictionary apriltag16h5 --profile cm5-universal-3000 --disable-weak-rescue --total-only --total-deep-stage-timing`

Outputs:

- v162 broad source sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v162_local_contrast_roi_sweep_worst_stills_disable_weak_20260605_codex`
- v163 aggressive low-res blackhat sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v163_lowbh_aggressive_sweep_worst_stills_disable_weak_20260605_codex`
- v164 sparse sample-mode sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v164_lowbh_sparse_sample_sweep_worst_stills_disable_weak_20260605_codex`
- v165 ROI-budget sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v165_lowbh_roi_budget_sweep_worst_stills_disable_weak_20260605_codex`
- v166 center4 final sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v166_lowbh_center4_final_sweep_worst_stills_disable_weak_20260605_codex`
- v167 contour sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v167_lowbh_contour_sweep_worst_stills_disable_weak_20260605_codex`

Reference no-weak baseline on these same 8 focused stills, from v161
preprocess sweep:

| Variant | Avg | Max | Detections |
| --- | ---: | ---: | ---: |
| `none`, weak disabled | `3.142 ms` | `4.288 ms` | 19 |

Broad local-contrast source sweep:

| Variant | Key args | Avg | Max | Detections |
| --- | --- | ---: | ---: | ---: |
| `lowbh_default` | `--low-res-blackhat-rois` | `12.128 ms` | `14.849 ms` | 135 |
| `lowbh_scale8` | `--low-res-blackhat-scale 8` | `7.725 ms` | `9.881 ms` | 123 |
| `lowbh_tight` | scale `8`, threshold `6`, max-rois `16` | `6.990 ms` | `10.034 ms` | 93 |
| `luma_tile` | `--luma-tile-rois` | `11.705 ms` | `16.709 ms` | 109 |

Interpretation:

- Low-res blackhat is the strongest local-contrast source. It produces real
  normal-path detections, not just near-decode evidence.
- Luma-tile insertion is also strong but slower than low-res blackhat.
- Default low-res blackhat produces too many ROIs and is far over budget.

Aggressive scale/ROI sweep:

| Variant | Key args | Avg | Max | Detections |
| --- | --- | ---: | ---: | ---: |
| `s16_t6` | scale `16`, threshold `6`, max-rois `12` | `5.546 ms` | `8.586 ms` | 53 |
| `s16_t6_r8` | scale `16`, threshold `6`, max-rois `8` | `5.462 ms` | `7.991 ms` | 30 |

Stage attribution on `s16_t6_r8`:

- The old full-cell sampled downsample was still expensive:
  about `1.74 ms` on `1280x960` frames.
- ROI tracing was already bounded under about `1.02 ms`.
- Decode/post could still spike on `j1` due extra detections and dedup/filter
  work.

Sparse sample-mode sweep:

| Variant | Key args | Avg | Max | Detections |
| --- | --- | ---: | ---: | ---: |
| `center4_r12` | scale `16`, center4 samples, max-rois `12` | `4.203 ms` | `6.993 ms` | 53 |
| `grid9_r12` | scale `16`, grid9 samples, max-rois `12` | `4.189 ms` | `7.307 ms` | 59 |
| `grid9_r8` | scale `16`, grid9 samples, max-rois `8` | `3.942 ms` | `6.339 ms` | 41 |

Stage attribution:

- Sparse sampling fixed the proposal floor:
  - `grid9_r8_j1` low-res blackhat downsample: `89.28 us`
  - morph: `256.28 us`
  - component: `126.96 us`
  - select: `17.33 us`
- Remaining cost is normal mask prep plus ROI trace/decode/post, not low-res
  proposal.

ROI-budget and contour sweeps:

| Variant | Key args | Avg | Max | Detections |
| --- | --- | ---: | ---: | ---: |
| `center4_r6` | center4, max-rois `6`, max-roi-area `20000` | `3.828 ms` | `5.184 ms` | 31 |
| `c4_r5_t6` | center4, threshold `6`, max-rois `5`, max-roi-area `19000` | `3.755 ms` | `5.073 ms` | 28 |
| `suzuki_ccomp` | `c4_r5_t6` plus explicit Suzuki CCOMP | `3.816 ms` | `5.135 ms` | 28 |
| `link_external` | same but link-runs external | `4.206 ms` | `5.731 ms` | 11 |

Best focused diagnostic so far:

- `c4_r5_t6`
- args:
  `--low-res-blackhat-rois`,
  `--low-res-blackhat-scale 16`,
  `--low-res-blackhat-sample-mode center4`,
  `--low-res-blackhat-threshold 6`,
  `--low-res-blackhat-max-rois 5`,
  `--low-res-blackhat-max-roi-area 19000`,
  `--low-res-blackhat-suppress-overlap-x100 65`,
  `--low-res-blackhat-candidate-suppress-overlap-x100 65`
- focused totals:
  `3.755 ms avg`, `5.073 ms max`, 28 detections.

Per-still IDs for `c4_r5_t6`:

| Still | Time | IDs |
| --- | ---: | --- |
| `cap001` | `3.402 ms` | `17;21` |
| `cap002` | `3.351 ms` | `22;23;26;27;28` |
| `c1` | `2.892 ms` | `3;8` |
| `c2` | `2.863 ms` | `3;8` |
| `c3` | `3.238 ms` | `3;4` |
| `j1` | `4.611 ms` | `1;2;3;4` |
| `j3` | `4.612 ms` | `1;6;11;13;21;22;26;27` |
| `j4` | `5.073 ms` | `11;14;19` |

Decision:

- Sparse low-res blackhat is the best replacement evidence source found in this
  investigation so far. It is much cheaper than full-frame CLAHE and produces
  real decoded outputs through the normal quad path.
- It is not accepted as production yet:
  - focused max is still slightly above `5 ms`;
  - the ID set can change rather than purely adding to the no-weak baseline,
    so dedup/post interaction needs protection;
  - full robot+still gate has not been run for this variant;
  - corner quality still needs overlay/pose review.
- Carry forward for deeper work:
  - use sparse `center4` or `grid9` sampling, not full-cell sampled downsample;
  - keep ROI budget around `5-6`;
  - gate by dictionary/profile so it does not contaminate robot
    `apriltag36h11` timing during diagnostics;
  - add an add-only/dedup-protected version so low-res ROIs cannot suppress
    normal-path detections.

### 2026-06-05 v168-v172 add-only sparse low-res blackhat diagnostics

Purpose:

- Convert the promising sparse low-res blackhat ROI source into an add-only
  diagnostic path.
- Preserve normal-path detections first, then trace/decode low-res ROIs and keep
  only new IDs.
- Test whether this avoids the ID-set perturbation seen when low-res ROIs are
  inserted before normal decode.

Existing mechanism:

- The detector already had `--low-res-blackhat-defer-after-rescue`.
- With `--low-res-blackhat-defer-proposal-after-rescue`, low-res proposal can be
  generated after normal decode and gated by normal unique detection count.
- Deferred merge calls `retain_auxiliary_new_ids_only`, so it is add-only by ID.

Patch:

- Changed the deferred low-res merge postprocess from full
  `postprocess_detections` to `postprocess_detections_for_rescue_trigger`.
- Rationale: normal detections have already been through full postprocess before
  the deferred merge; the add-only branch only needs dedup/filter protection for
  new auxiliary detections.

v170 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_lowbh_deferred_lightpost_diag_20260605_codex_v170`
- SHA: `f83633b8914448c9294a1ecde8f767344c7ba3301492260dce6fbe7ded8c7821`

Focused outputs:

- v168 existing deferred add-only:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v168_lowbh_deferred_addonly_worst_stills_disable_weak_20260605_codex`
- v169 proposal-gated existing deferred add-only:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v169_lowbh_defer_proposal_addonly_worst_stills_disable_weak_20260605_codex`
- v170 proposal-gated add-only after lighter deferred postprocess:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v170_lowbh_defer_lightpost_addonly_worst_stills_disable_weak_20260605_codex`
- v171 exact-2 trigger sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v171_lowbh_exact2_budget_worst_stills_disable_weak_20260605_codex`
- v172 tiny-budget exact-2 sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v172_lowbh_exact2_tinybudget_worst_stills_disable_weak_20260605_codex`

Common focused command shape:

- `--dictionary apriltag16h5 --profile cm5-universal-3000 --disable-weak-rescue --total-only --total-deep-stage-timing`

Focused comparison:

| Variant | Key behavior | Avg | Max | Detections |
| --- | --- | ---: | ---: | ---: |
| v166 `c4_r5_t6` | inserted before normal decode | `3.755 ms` | `5.073 ms` | 28 |
| v168 `c4_r5_t6_defer` | add-only, proposal before normal decode | `4.522 ms` | `6.769 ms` | 29 |
| v169 `prop_min2_max3` | add-only, proposal after normal decode, trigger `2..3` | `4.027 ms` | `5.772 ms` | 28 |
| v170 `prop_min2_max3` | v169 plus lighter deferred postprocess | `3.909 ms` | `5.542 ms` | 28 |
| v171 `exact2_r3` | v170, trigger exactly `2`, max-rois `3` | `3.803 ms` | `5.091 ms` | 24 |
| v172 `exact2_r2_t6` | v170, trigger exactly `2`, max-rois `2` | `3.706 ms` | `4.597 ms` | 22 |
| v172 `exact2_r3_a14` | v170, trigger exactly `2`, max-rois `3`, max-area `14000` | `3.650 ms` | `4.752 ms` | 23 |

Best focused under-5 candidate:

- v172 `exact2_r3_a14`
- args:
  `--low-res-blackhat-rois`,
  `--low-res-blackhat-defer-after-rescue`,
  `--low-res-blackhat-defer-proposal-after-rescue`,
  `--low-res-blackhat-scale 16`,
  `--low-res-blackhat-sample-mode center4`,
  `--low-res-blackhat-threshold 6`,
  `--low-res-blackhat-max-rois 3`,
  `--low-res-blackhat-max-roi-area 14000`,
  `--low-res-blackhat-suppress-overlap-x100 65`,
  `--low-res-blackhat-candidate-suppress-overlap-x100 65`,
  `--low-res-blackhat-defer-trigger-min-detections 2`,
  `--low-res-blackhat-defer-trigger-max-detections 2`

Per-still IDs for v172 `exact2_r3_a14`:

| Still | Time | IDs | Add-only contribution |
| --- | ---: | --- | --- |
| `cap001` | `3.945 ms` | `17;21` | none |
| `cap002` | `2.777 ms` | `22;26;27;28` | none |
| `c1` | `2.888 ms` | `3;8` | none |
| `c2` | `2.904 ms` | `3;8` | none |
| `c3` | `2.959 ms` | `3;4` | none |
| `j1` | `4.752 ms` | `1;3` | none |
| `j3` | `4.703 ms` | `1;6;11;13;26;27` | `11;1;6;13` |
| `j4` | `4.274 ms` | `8;9;11` | skipped by exact-2 trigger |

Full diagnostic gate for v170 `exact2_r3_a14`:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v170_lowbh_exact2_r3_a14_diag_20260605_codex`
- command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_lowbh_deferred_lightpost_diag_20260605_codex_v170 --profile cm5-universal-3000 --disable-weak-rescue --low-res-blackhat-rois --low-res-blackhat-defer-after-rescue --low-res-blackhat-defer-proposal-after-rescue --low-res-blackhat-scale 16 --low-res-blackhat-sample-mode center4 --low-res-blackhat-threshold 6 --low-res-blackhat-max-rois 3 --low-res-blackhat-max-roi-area 14000 --low-res-blackhat-suppress-overlap-x100 65 --low-res-blackhat-candidate-suppress-overlap-x100 65 --low-res-blackhat-defer-trigger-min-detections 2 --low-res-blackhat-defer-trigger-max-detections 2 --low-res-blackhat-skip-apriltag36h11`
- `--allow-diagnostic --no-fail`
- `RAYON_NUM_THREADS=4`

| Scope | Avg | P50 | P90 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| combined | `2.791 ms` | `2.750 ms` | `3.031 ms` | `3.205 ms` | `4.657 ms` | `7.068 ms` |
| robot | `2.811 ms` | `2.754 ms` | `3.030 ms` | `3.192 ms` | `4.588 ms` | `7.068 ms` |
| stills | `2.180 ms` | `2.157 ms` | `3.380 ms` | `4.273 ms` | `5.024 ms` | `5.024 ms` |

Quality:

- robot detections: `2999`
- still quality: `1 OK / 67 LOW`
- slowest stills:
  - `j3`: `5.024 ms`, 6 detections
  - `j1`: `4.703 ms`, 2 detections
  - `j5`: `4.301 ms`, 1 detection
  - `j4`: `4.273 ms`, 3 detections

Interpretation:

- Add-only sparse low-res blackhat solves the earlier ID perturbation problem:
  it no longer suppresses normal detections.
- The exact-2 tiny-budget variants can stay under `5 ms` on the focused tail
  while adding a small number of real decoded IDs.
- The quality recovery is far too weak to replace old weak rescue. Full gate
  remains `1 OK / 67 LOW` with weak rescue disabled.
- Full diagnostic robot timing is not production-acceptable and should not be
  treated as comparable to v113. This run disabled weak rescue and used
  diagnostic flags; it exists to validate the add-only low-res evidence path.

Decision:

- Keep the lighter deferred postprocess patch.
- Do not accept v170/v172 as production detector.
- Carry forward sparse low-res blackhat only as a bounded add-only evidence
  primitive.
- Next useful work is candidate ranking/trigger quality, not more ROI count:
  the exact-2 `r3_a14` path is fast enough, but it finds too few of the right
  tags. It needs better top-3 selection or a cheap direct validation score before
  ROI tracing.

### 2026-06-05 v173-v184 low-res candidate and weak-tail attribution

Purpose:

- Determine whether sparse low-res blackhat is failing because useful candidates
  are ranked below the tiny ROI budget, or because the signal is absent.
- Re-check the current v113 weak-rescue tail with explicit source and stage
  attribution.
- Test existing weak-rescue trace budget/splitting knobs before adding a new
  implementation path.

v173 score-mode sweep, v170 binary, weak rescue disabled, exact-2 trigger,
focused worst stills:

| Variant | Avg | Max | Detections | Notes |
| --- | ---: | ---: | ---: | --- |
| `score_mean` | `3.751 ms` | `4.731 ms` | 23 | same IDs as v172-style mean |
| `score_sum` | `3.581 ms` | `4.790 ms` | 23 | no quality gain |
| `score_compact` | `3.649 ms` | `4.872 ms` | 25 | best bounded score mode |
| `score_weakdark` | `3.633 ms` | `4.821 ms` | 23 | no quality gain |
| `score_mean_extra` | `3.715 ms` | `4.924 ms` | 23 | no quality gain |
| `score_compact_extra` | `3.791 ms` | `5.231 ms` | 25 | worse max |

Decision:

- Ranking mode alone is not enough. `compact` is the best score, but it still
  only recovers a small subset of hard-still IDs.

v174/v176 candidate/source probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v174_lowbh_candidate_csv_worst_stills_20260605_codex`
- Source output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v176_lowbh_deferred_source_j3_j1_j4_20260605_codex`
- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_lowbh_deferred_lightpost_diag_20260605_codex_v170`
- SHA:
  `f83633b8914448c9294a1ecde8f767344c7ba3301492260dce6fbe7ded8c7821`
- Common args:
  `--disable-weak-rescue`,
  `--low-res-blackhat-rois`,
  `--low-res-blackhat-defer-after-rescue`,
  `--low-res-blackhat-defer-proposal-after-rescue`,
  `--low-res-blackhat-scale 16`,
  `--low-res-blackhat-sample-mode center4`,
  `--low-res-blackhat-threshold 6`,
  `--low-res-blackhat-max-rois 12`,
  `--low-res-blackhat-max-roi-area 14000`,
  `--low-res-blackhat-score compact`

Reference coverage against v113 solved corners:

| Still | v113 reference IDs | Low-res candidates | Reference centers covered |
| --- | ---: | ---: | ---: |
| `j1` | 30 | 8 | 7 |
| `j4` | 30 | 4 | 3 |
| `j3` | 30 | 9 | 12 |

Wide low-res result:

| Still | Total | Final detections | Deferred added IDs |
| --- | ---: | ---: | --- |
| `j1` | `5.06 ms` | 2 | none |
| `j4` | `5.39 ms` | 3 | none |
| `j3` | `5.95 ms` | 14 | `16;11;1;6;2;7;12;17;22;3;8;13` |

Interpretation:

- Sparse low-res blackhat is a real add-only evidence source for `j3`.
- It is not an everything detector:
  - `j1` and `j4` proposal coverage is very low;
  - even covered `j1` candidates do not produce deferred decoded quads through
    the current trace path.
- This rules out simply raising the low-res ROI budget as the production answer.

v177/v178 low-res ROI budget knee:

Exact-2 trigger, `compact` score, weak rescue disabled:

| Max ROIs | Avg | Max | Detections | `j3` detections |
| ---: | ---: | ---: | ---: | ---: |
| 3 | `3.638 ms` | `4.708 ms` | 25 | 8 |
| 4 | `3.915 ms` | `6.927 ms` | 26 | 9 |
| 5 | `4.264 ms` | `7.421 ms` | 27 | 10 |
| 6 | `3.710 ms` | `5.060 ms` | 28 | 11 |
| 7 | `3.772 ms` | `5.379 ms` | 29 | 12 |
| 8 | `3.797 ms` | `5.488 ms` | 30 | 13 |
| 9 | `3.731 ms` | `5.320 ms` | 31 | 14 |

Decision:

- Top-9 low-res budget can recover `j3` up to 14 detections, but still misses
  most still quality and remains around the `5 ms` ceiling on focused cases.
- Top-3 remains the only clean under-5 focused low-res option, but quality is too
  weak. Low-res blackhat should stay a bounded auxiliary primitive, not replace
  weak rescue.

v180/v181/v183 v113 weak-rescue source and timing:

- v113 binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diffid_dedup_profile_neon_20260604_codex_v113`
- v113 SHA:
  `f612eebf0e10dc1fb8d1db663f231fe67e20c60158efd34847b2de2ec3f2e613`
- Source output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v180_v113_weak_source_j1_j4_j3_20260605_codex`
- Timing output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v183_v113_deep_explicit_parallel_j1_j4_j3_20260605_codex`

Source attribution:

| Still | Solving weak-rescue source | Added/source detections |
| --- | --- | ---: |
| `j1` | `full/low_evidence_bright_board` | 33 rows |
| `j3` | `full/bright_board_cluster` | 31 rows |
| `j4` | `full/many_fragment` | 31 rows |

Explicit parallel/LPT timing:

| Still | Total | Weak rescue | Weak mask | Weak proposal | Weak trace | Trace ROIs | Trace area | Detections |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `j1` | `9.633 ms` | `8.25 ms` | `2.44 ms` | `0.381 ms` | `4.77 ms` | 2 | 589,248 | 30 |
| `j3` | `15.377 ms` | `13.82 ms` | `3.51 ms` | `0.511 ms` | `8.16 ms` | 2 | 1,351,680 | 30 |
| `j4` | `11.977 ms` | `9.90 ms` | `1.32 ms` | `1.31 ms` | `3.82 ms` | 42 | 414,471 | 30 |

Interpretation:

- The still tail is not decode/post. It is weak-rescue mask/proposal/trace.
- `RAYON_NUM_THREADS=4` and explicit ROI LPT do not fix the tail because the
  dominant work is too much weak-rescue image/ROI work, especially giant trace
  areas on `j1` and `j3`.
- The three hard stills are solved by different weak-rescue families, so a
  single low-res blackhat inverse-mask path cannot cover all of them.

v184 existing weak trace budget/splitting sweep:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v184_v113_trace_budget_tail_sweep_20260605_codex`
- Tested:
  `--weak-rescue-split-large-trace-rois`,
  `--weak-rescue-trace-budget-us`,
  geometry-ranked budget tiles, foreground-ranked budget tiles.

Representative results:

| Variant | `j1` | `j3` | `j4` | Decision |
| --- | --- | --- | --- | --- |
| baseline | `30 @ 10.044 ms` | `30 @ 12.808 ms` | `30 @ 12.441 ms` | quality OK, too slow |
| `split_320` | `29 @ 8.498 ms` | `27 @ 16.871 ms` | `30 @ 13.304 ms` | slower/worse on `j3` |
| `budget2500_geo` | `24 @ 12.928 ms` | `2 @ 18.877 ms` | `12 @ 19.586 ms` | rejected |
| `budget3500_geo` | `28 @ 14.130 ms` | `2 @ 20.148 ms` | `16 @ 20.318 ms` | rejected |
| `budget2500_fg` | `23 @ 10.335 ms` | `2 @ 13.584 ms` | `12 @ 13.863 ms` | rejected |
| `budget2000_geo` | `20 @ 11.003 ms` | `2 @ 23.185 ms` | `9 @ 18.607 ms` | rejected |

Decision:

- Existing budgeted trace knobs are not a viable bounded replacement. They
  reduce some traced area but add tiling/ranking overhead, lose many detections,
  and often become slower.
- Next implementation target remains a new local geometry conversion kernel:
  use cheap attention signals to find tag centers/windows, then fit real
  corners locally without full weak-rescue mask/proposal/trace fanout.

v185-v189 projection add-rescue diagnostic:

- Current source/binary path:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_add_rescue_current_20260605_codex_v186`
- SHA:
  `f83633b8914448c9294a1ecde8f767344c7ba3301492260dce6fbe7ded8c7821`
- Dataset:
  focused hard still subset: `cap001`, `cap002`, `cap010`, `cap016`,
  `cap021`, `c3`, `j3`, `j4`, `m2`
- Command shape:
  `--dictionary apriltag16h5 --profile cm5-universal-3000 --total-only
  --total-deep-stage-timing --disable-weak-rescue`
- Diagnostic env:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MODE=two_stage_fast_joint_fast_micro`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_FIRST_RERANK=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_POOL_LIMIT=21`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_ONLY=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_SCALE_X100=100`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_SCALES_X100=100,150,200`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_ORDER_X100=100,200,150`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_SCALE_SEED_BUCKET=8`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_EMIT_LIMIT=13`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_LIMIT=13`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MAX_PER_NEAR_ID=2`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_REFINE_MAX_MICRO_PER_NEAR_ID=1`,
  `RAYON_NUM_THREADS=4`

Reproduction correction:

- v185/v186 missed the stored v154 behavior because the add-rescue run omitted
  `EIDOS_TILE_SEED_PROJECTION_FIT_BASE_SCALE_X100=100`; the default base scale
  changes windows enough to kill some refinements.
- v187 restored base scale 100 but still missed `cap001`/`cap002`; stored v154
  also depended on `EIDOS_TILE_SEED_PROJECTION_FIT_FAST_JOINT_SEARCH=24`.

v187 with base scale 100, default fast-joint search:

| Still | Total | Existing before add | Added | Final detections |
| --- | ---: | ---: | ---: | ---: |
| `cap001` | `7.635 ms` | 2 | 0 | 2 |
| `cap002` | `6.673 ms` | 4 | 0 | 4 |
| `cap010` | `7.254 ms` | 13 | 0 | 13 |
| `cap016` | `6.184 ms` | 0 | 1 | 1 |
| `cap021` | `6.880 ms` | 12 | 0 | 12 |
| `c3` | `6.908 ms` | 2 | 0 | 2 |
| `j3` | `8.969 ms` | 2 | 1 | 3 |
| `j4` | `9.282 ms` | 3 | 0 | 3 |
| `m2` | `4.446 ms` | 8 | 1 | 9 |

v189 with base scale 100 and fast-joint search 24:

| Still | Total | Projection elapsed | Existing before add | Added | Final IDs |
| --- | ---: | ---: | ---: | ---: | --- |
| `cap001` | `8.643 ms` | `5.649 ms` | 2 | 2 | `8;17;21;25` |
| `cap002` | `6.641 ms` | `3.902 ms` | 4 | 1 | `0;22;26;27;28` |
| `cap010` | `7.057 ms` | n/a | 13 | 0 | unchanged |
| `cap016` | `6.180 ms` | n/a | 0 | 0 | none |
| `cap021` | `6.534 ms` | n/a | 12 | 0 | unchanged |
| `c3` | `6.776 ms` | `4.194 ms` | 2 | 1 | `3;4;18` |
| `j3` | `8.622 ms` | `4.649 ms` | 2 | 1 | `12;26;27` |
| `j4` | `9.326 ms` | `4.906 ms` | 3 | 1 | `8;9;11;13` |
| `m2` | `4.281 ms` | n/a | 8 | 0 | unchanged |

Corner-quality warning:

- `cap002` added ID0 corners are plausible enough to investigate:
  `875:538|632:542|632:343|867:341`.
- Several other added detections have giant/axis-aligned corners and should not
  count as progress until filtered or corrected:
  - `cap001` ID8: `1075:530|624:530|624:139|1075:139`
  - `c3` ID18: `710:498|710:59|1149:59|1149:498`
  - `j3` ID12: `84:462|489:462|489:879|84:879`
  - `j4` ID13: `422:833|55:833|63:382|426:377`

Decision:

- Projection add-rescue is useful evidence because it can recover real decoded
  IDs that weak rescue currently owns, including `cap002` ID0.
- It is not production-ready:
  - focused still totals are still above the `5 ms` max target;
  - exact decode alone permits bad corner geometry;
  - it currently acts as a diagnostic second path, not the single production
    detector.
- Next step is to gate projection additions by measurable quad quality
  (`grid_score`, geometric stability, boundary alignment, quiet-zone contrast,
  max side/shape) and sweep whether `cap002` ID0 survives while giant corners
  are rejected.

v190 projection quality-gate diagnostic:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_add_rescue_quality_gate_20260605_codex_v190`
- SHA:
  `bb92678c874ae243dd15b4e9cbf187b53633d3f4b20318692187aa34a7bd3388`
- Source change:
  projection add-rescue can now be gated by env-only quality thresholds before
  appending a refined detection:
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MIN_GRID_X100`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MIN_GEO_STABLE`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MIN_BOUNDARY_MEAN`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_BOUNDARY_OFFSET`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MIN_QUIET_CONTRAST`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_SIDE`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_SIDE_RATIO_X1000`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_DIAG_RATIO_X1000`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_ANGLE_ERROR_DEG`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MIN_BBOX_FILL_X1000`
- Verification:
  `cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed locally; `cross build --release --target aarch64-unknown-linux-musl
  -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed and deployed to CM5.

Quality-gate sweep:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v190_projection_quality_gate_sweep_20260605_codex`
- Common diagnostic config:
  v189 projection settings with `FAST_JOINT_SEARCH=24`, base scale 100,
  weak rescue disabled, `RAYON_NUM_THREADS=4`.

| Variant | `cap001` | `cap002` | `c3` | `j3` | `j4` | Decision |
| --- | --- | --- | --- | --- | --- | --- |
| baseline | `4 IDs @ 7.96 ms`, adds bad ID8 and ID25 | `5 IDs @ 7.09 ms`, adds ID0 | bad ID18 added | bad ID12 added | bad ID13 added | rejected: bad corners |
| `MAX_SIDE=280` | `3 IDs @ 7.63 ms`, keeps ID25 and drops giant ID8 | `5 IDs @ 6.86 ms`, keeps ID0 | drops bad ID18 | drops bad ID12 | drops bad ID13 | quality triage works, time still bad |
| shape + `MAX_SIDE=280` | `3 IDs @ 7.71 ms`, keeps ID25 | `5 IDs @ 6.79 ms`, keeps ID0 | drops bad ID18 | drops bad ID12 | drops bad ID13 | no meaningful speed gain |

Important result:

- A cheap max-side gate is enough to reject the obvious giant-corner false
  additions while preserving the useful `cap001` ID25 and `cap002` ID0.
- This does not reduce runtime because the gate runs after projection/refine.
  It is a correctness gate, not a latency fix.

Projection budget sweep with `MAX_SIDE=280`:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v190_projection_budget_maxside_sweep_20260605_codex`

| Variant | `cap001` | `cap002` | Worst focused still |
| --- | --- | --- | --- |
| `emit6/refine6/pool12` | misses ID25, `7.07 ms` | misses ID0, `6.14 ms` | `j4 8.53 ms` |
| `emit8/refine8/pool16` | misses ID25, `7.39 ms` | keeps ID0, `6.72 ms` | `j4 9.31 ms` |
| `emit10/refine10/pool18` | misses ID25, `7.24 ms` | keeps ID0, `7.31 ms` | `j4 9.22 ms` |
| `emit12/refine12/pool21` | keeps ID25, `7.40 ms` | keeps ID0, `6.81 ms` | `j4 9.75 ms` |

Decision:

- `cap002` ID0 appears earlier than `cap001` ID25.
- The useful two-ID projection path needs roughly the expensive `emit12/refine12`
  budget with current ordering.
- Reducing candidate budget alone is not the latency answer.

Low-count trigger sweep:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v190_projection_trigger_sweep_20260605_codex`
- Added:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_EXISTING=4` or `5`
  with `MAX_SIDE=280`.

| Variant | High-count solved stills | `cap001` | `cap002` | Low-count non-helpful stills |
| --- | --- | --- | --- | --- |
| `max4_emit12` | `cap010 2.60 ms`, `cap021 2.62 ms`, `m2 1.62 ms` | keeps ID25, `7.49 ms` | keeps ID0, `6.74 ms` | `c3 7.02`, `j3 8.81`, `j4 9.62 ms` |
| `max5_emit12` | `cap010 2.79 ms`, `cap021 2.59 ms`, `m2 1.69 ms` | keeps ID25, `7.47 ms` | keeps ID0, `6.54 ms` | `c3 6.88`, `j3 8.72`, `j4 9.42 ms` |
| `max4_emit8` | `cap010 2.67 ms`, `cap021 2.80 ms`, `m2 1.58 ms` | misses ID25, `7.47 ms` | keeps ID0, `6.37 ms` | `c3 6.32`, `j3 8.54`, `j4 8.77 ms` |

Decision:

- Existing-count gating is useful to avoid taxing already-solved high-count
  frames, but it does not fix the tail because `c3`, `j3`, and `j4` are also
  low-count and still run the expensive projection path without useful accepted
  additions.
- The next latency target is not more append-time quality filtering. We need an
  early rejection/classifier before projection refinement or a cheaper refiner:
  classify candidates likely to exceed `MAX_SIDE` or fail local geometry before
  running fast-joint/micro refinement, and/or reorder candidates so `cap001`
  ID25 and `cap002` ID0 arrive earlier.

v191 projection pre-refine max-side gate:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_premax_gate_20260605_codex_v191`
- SHA:
  `9ea3a05c1df9a57f46cc3f36b501509299b04b1fc25f272cac1de4ca18c8c453`
- Source change:
  when `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_SIDE` is set, projection
  add-rescue now rejects oversized candidate windows before near-decode,
  fast-joint refinement, and micro refinement. This keeps the existing
  append-time quality gate but avoids some refinement cost for oversized
  candidates.
- Verification:
  `cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed locally; CM5 release build and deployment succeeded.

v191 focused `MAX_SIDE=280` result:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v191_projection_premax_gate_focus_20260605_codex`

| Still | Total | Projection elapsed | Added | IDs |
| --- | ---: | ---: | ---: | --- |
| `cap001` | `7.22 ms` | `4.126 ms` | 1 | `17;21;25` |
| `cap002` | `6.21 ms` | `3.353 ms` | 1 | `0;22;26;27;28` |
| `c3` | `6.72 ms` | `4.103 ms` | 0 | `3;4` |
| `j3` | `8.11 ms` | `4.222 ms` | 0 | `26;27` |
| `j4` | `8.39 ms` | `4.002 ms` | 0 | `8;9;11` |

Compared to v190 `MAX_SIDE=280`, this preserves the useful `cap001`/`cap002`
additions and saves roughly `0.3-1.1 ms` on several no-add cases, but it is
still far above the `5 ms` max target on low-count stills.

v191 trigger + premax result:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v191_projection_premax_trigger_focus_20260605_codex`

| Variant | `cap001` | `cap002` | Solved high-count stills | Low-count no-add stills |
| --- | --- | --- | --- | --- |
| `max4_emit12_MAX_SIDE280` | keeps ID25, `7.04 ms` | keeps ID0, `6.17 ms` | `cap010 2.77`, `cap021 2.60`, `m2 1.53 ms` | `c3 6.31`, `j3 8.45`, `j4 8.46 ms` |
| `max4_emit8_MAX_SIDE280` | misses ID25, `10.64 ms` | keeps ID0, `6.08 ms` | `cap010 2.61`, `cap021 2.77`, `m2 1.54 ms` | `c3 5.95`, `j3 8.15`, `j4 8.53 ms` |

Decision:

- The early max-side gate is directionally correct but not enough.
- `emit8` still misses `cap001` ID25, so candidate ordering/refinement budget
  remains a quality bottleneck.
- High-count trigger plus premax fixes unnecessary cost on already-solved stills
  but cannot solve the low-count tail.

v191 side-threshold sweep:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v191_projection_premax_side_sweep_20260605_codex`
- Common config:
  `ADD_RESCUE_MAX_EXISTING=4`, `emit12/refine12/pool21`,
  `FAST_JOINT_SEARCH=24`.

| Max side | `cap001` | `cap002` | `c3` | `j3` | `j4` |
| ---: | --- | --- | --- | --- | --- |
| 260 | keeps ID25, `7.39 ms` | keeps ID0, `6.19 ms` | `6.17 ms` | `8.25 ms` | `8.59 ms` |
| 250 | keeps ID25, `6.84 ms` | keeps ID0, `6.26 ms` | `6.42 ms` | `8.21 ms` | `8.46 ms` |
| 240 | keeps ID25, `7.19 ms` | misses ID0, `6.16 ms` | `6.09 ms` | `8.28 ms` | `8.79 ms` |

Decision:

- `MAX_SIDE=250` is the tightest useful setting for this diagnostic subset.
- Going to 240 loses `cap002` ID0.
- Tightening side threshold alone is not a tail fix.

v192 skip-existing-near diagnostic:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_skip_existing_near_20260605_codex_v192`
- SHA:
  `f028299aaef4fffe03a413a04bd5c555b4035b8c7461d735871ed77bd87345bb`
- Source change:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_SKIP_EXISTING_NEAR_ID=1`
  skips fast-joint/micro refinement when the near-decode ID is already present
  in existing detections, because add-rescue only appends new IDs.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v192_projection_skip_existing_near_focus_20260605_codex`
- Config:
  `MAX_EXISTING=4`, `MAX_SIDE=250`, `emit12/refine12/pool21`,
  `FAST_JOINT_SEARCH=24`, skip-existing-near enabled.

| Still | Total | Projection elapsed | Added | IDs |
| --- | ---: | ---: | ---: | --- |
| `cap001` | `7.05 ms` | `3.914 ms` | 1 | `17;21;25` |
| `cap002` | `6.20 ms` | `3.427 ms` | 1 | `0;22;26;27;28` |
| `cap010` | `3.07 ms` | `0 ms` | 0 | high-count skipped |
| `cap016` | `6.05 ms` | `3.315 ms` | 0 | none |
| `cap021` | `2.68 ms` | `0 ms` | 0 | high-count skipped |
| `c3` | `6.13 ms` | `3.609 ms` | 0 | `3;4` |
| `j3` | `8.50 ms` | `4.147 ms` | 0 | `26;27` |
| `j4` | `8.36 ms` | `4.011 ms` | 0 | `8;9;11` |
| `m2` | `1.53 ms` | `0 ms` | 0 | high-count skipped |

Decision:

- Skipping existing near IDs preserves the useful `cap001`/`cap002` additions.
- The latency win is tiny. The expensive no-add work is mostly not refining
  already-solved IDs; it is refining ambiguous/new near decodes that do not
  survive final quality/addition.
- Next useful diagnostic needs per-candidate refinement accounting and/or a
  cheap ranking signal before refinement. Candidate budget/side gates alone have
  not produced a production-shaped replacement for weak rescue.

v193/v194 projection candidate and stage timing:

- v193 binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_candidate_trace_20260605_codex_v193`
- v193 SHA:
  `8786c1934ea8646f12de94fae518161d38e64dce8416abb30c32a2d517caadac`
- v194 binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_stage_timing_20260605_codex_v194`
- v194 SHA:
  `93fbdd857a91bdd63da2814fdab93a8c5a08f635b897965fb4dbed6913d90cda`
- Source changes:
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRACE_CSV` logs per-candidate
    near decode, fast/micro attempts, timings, final decode, quality acceptance,
    and append outcome.
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_STAGE_CSV` logs add-rescue seed
    ROI generation, candidate generation, fast stage, micro stage, append, and
    trace overhead.
- Verification:
  local `cargo check` passed; CM5 release builds and deployment succeeded.

v193 candidate trace:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v193_projection_candidate_trace_focus_20260605_codex`
- Config:
  `MAX_EXISTING=4`, `MAX_SIDE=250`, `emit12/refine12/pool21`,
  `FAST_JOINT_SEARCH=24`, skip-existing-near enabled.

Useful additions:

| Still | Added ID | Rank | Near decode | Fast exact | Micro | Grid | Max side | Corners |
| --- | ---: | ---: | --- | --- | --- | ---: | ---: | --- |
| `cap001` | 25 | 6 | `26 / h2` | `25 / h0` | not used | `46.015` | `231.000` | `789:195|1008:195|1008:426|789:426` |
| `cap002` | 0 | 4 | `0 / h2` | none | `0 / h0` | `106.429` | `243.033` | `632:343|867:341|875:538|632:542` |

No-add work:

| Still | Candidates | Pre-refine pass | Fast attempts / time | Micro attempts / time | Appended |
| --- | ---: | ---: | ---: | ---: | ---: |
| `cap016` | 12 | 7 | 5 / `87 us` | 4 / `294 us` | 0 |
| `c3` | 12 | 7 | 6 / `110 us` | 5 / `506 us` | 0 |
| `j3` | 12 | 7 | 4 / `71 us` | 3 / `285 us` | 0 |
| `j4` | 12 | 7 | 3 / `66 us` | 2 / `203 us` | 0 |

Decision:

- Fast-joint and micro refinement are not the main cost. They are sub-ms on the
  no-add cases.
- The useful `cap001` and `cap002` additions are mid-rank candidates, not first
  or second. Simple `emit8` loses `cap001` ID25.

v194 stage timing:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v194_projection_stage_timing_focus_20260605_codex`
- Same config as v193, stage CSV only.

| Still | Total | Projection | Seed | Candidate | Fast | Micro | Appended |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `cap001` | `7.34 ms` | `4.066 ms` | `2.453 ms` | `0.251 ms` | `0.326 ms` | `0.885 ms` | 1 |
| `cap002` | `7.45 ms` | `4.668 ms` | `3.003 ms` | `0.252 ms` | `0.912 ms` | `0.333 ms` | 1 |
| `cap016` | `6.27 ms` | `3.422 ms` | `2.445 ms` | `0.190 ms` | `0.331 ms` | `0.345 ms` | 0 |
| `c3` | `6.61 ms` | `3.801 ms` | `2.421 ms` | `0.150 ms` | `0.417 ms` | `0.622 ms` | 0 |
| `j3` | `8.37 ms` | `4.237 ms` | `3.274 ms` | `0.214 ms` | `0.270 ms` | `0.366 ms` | 0 |
| `j4` | `8.60 ms` | `4.145 ms` | `3.220 ms` | `0.276 ms` | `0.274 ms` | `0.249 ms` | 0 |

Decision:

- The add-rescue tail is now mostly seed ROI generation, not projection
  refinement.
- `EIDOS_TILE_SEED_PROJECTION_FIT_MAX_ROIS` does not fix it. Sweeping 8, 12,
  16, 24, and 32 max ROIs still produced near-identical seed time because the
  function samples and scores the whole tile grid before truncating emitted
  ROIs.

Tile scan sweeps:

- Max-ROI sweep output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v194_projection_maxrois_sweep_20260605_codex`
- Tile/sample sweep output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v194_projection_tile_scan_sweep_20260605_codex`
- 16px tile sample sweep output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v194_projection_tile_sample_sweep_20260605_codex`
- Full-sample radius sweep output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v194_projection_radius_fullsample_sweep_20260605_codex`

Relevant results:

| Variant | Seed cost | `cap001` | `cap002` | No-add stills |
| --- | ---: | --- | --- | --- |
| baseline `16/s1/r2` | `2.4-3.3 ms` | keeps ID25 | keeps ID0 | still `6-8.6 ms` totals |
| `16/s2/r2` | `1.0-1.3 ms` | keeps ID25 | adds ID14, misses ID0 | some totals near `4.7-7.1 ms` |
| `16/s4/r1` | `0.45-0.60 ms` | keeps ID25 | misses ID0 | no-add totals `4.1-6.4 ms` |
| `32/s4/r1` | `0.25-0.40 ms` | keeps ID25 | misses ID0 | no-add totals `4.2-6.7 ms` |
| `40/s4/r1` | `0.22-0.30 ms` | adds extra IDs `6;8;25` | misses ID0 | mixed/bad quality risk |

Decision:

- Coarse tile sampling is fast enough to be interesting, but it loses the key
  `cap002` ID0 recovery.
- Full sampling preserves `cap002` ID0 but spends too much time in seed
  generation.
- Smaller local radius with full sampling preserves `cap002` but does not
  materially reduce seed cost.
- The next implementation target is not more projection/refine tuning. It is a
  cheaper seed source for projection:
  - reuse already-computed mask/run evidence instead of re-sampling the full
    image tile grid;
  - or implement a fast low-resolution/integral/SIMD tile statistic pass that
    preserves the `cap002` seed ordering while costing closer to the `s4`
    variants.

v195-v197 seed-source and dense tile-stat follow-up:

- v195 binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_run_seed_20260605_codex_v195`
- v195 SHA:
  `2608c07bac34e63069327a559fca31390aab243684c0e9172509fd548e52dc2b`
- v195 output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v195_projection_run_seed_focus_20260605_codex`
- Config: same projection add-rescue settings as v194, but
  `EIDOS_TILE_SEED_PROJECTION_FIT_SEED_MODE=run_seed`, with
  `EIDOS_TILE_SEED_PROJECTION_FIT_MAX_RUN_SEEDS` swept across
  `128,256,512,1024,2048`.

v195 result:

- `run_seed` is worse than dense tile seeding for this failure class.
- It did not recover `cap001` ID25 or `cap002` ID0 at any tested seed limit.
- Seed time started around `4.0-6.8 ms` at low limits and grew to
  `12.7-14.3 ms` on high-limit hard cases.
- Example totals:

| Variant | `cap001` | `cap002` | `j3` | `j4` |
| --- | ---: | ---: | ---: | ---: |
| max seeds 128 | `7.819 ms`, IDs `17;21` | `10.678 ms`, IDs `22;26;27;28` | `11.491 ms` | `11.504 ms` |
| max seeds 2048 | `17.873 ms`, IDs `17;21` | `17.805 ms`, IDs `22;26;27;28` | `19.803 ms` | `19.761 ms` |

Decision:

- Run-based seed generation is not the cheap replacement for tile seeding.
- It has both bad ordering for the useful dim targets and worse seed cost.

v196 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_component_rois_20260605_codex_v196`
- SHA:
  `8be59e810ea34b18e4586d10e799abbb060069bf9286f17f28b1832f626c6bcc`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v196_projection_component_rois_focus_20260605_codex`
- Config: same projection add-rescue settings, but
  `EIDOS_TILE_SEED_PROJECTION_FIT_SEED_MODE=component_rois`.

v196 component-ROI seed result:

| Still | Total | Projection | Seed | IDs | Appended |
| --- | ---: | ---: | ---: | --- | ---: |
| `cap001` | `5.040 ms` | `1.945 ms` | `0.000 ms` | `14;17;21` | 1 |
| `cap002` | `5.227 ms` | `2.379 ms` | `0.000 ms` | `5;22;26;27;28` | 2 |
| `cap016` | `4.175 ms` | `0.945 ms` | `0.002 ms` | `24` | 1 |
| `c3` | `3.333 ms` | `0.826 ms` | `0.001 ms` | `3;4` | 0 |
| `j3` | `5.076 ms` | `1.228 ms` | `0.005 ms` | `11;26;27` | 1 |
| `j4` | `6.548 ms` | `1.983 ms` | `0.001 ms` | `2;8;9;11` | 1 |

Decision:

- Reusing `component_rois` proves that the seed source can be essentially free.
- But the quality is unacceptable: it misses `cap001` ID25 and `cap002` ID0 and
  appends wrong IDs/corners on several stills.
- Main component ROIs alone do not contain the hard dim evidence.

v196 middle-tile sweep:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v196_projection_mid_tile_seed_cap001_cap002_sweep_20260605_codex`
- Swept `--luma-tile-width 20,24,28,32`,
  `--luma-tile-sample-step 2,3,4`, and
  `--luma-tile-local-radius 1,2` on `cap001`/`cap002`.

Decision:

- No tested middle-tile configuration recovered `cap001` ID25 or `cap002` ID0.
- The useful evidence still requires dense 16px tile sampling in the current
  scoring scheme.

v197 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_dense16_tile_stats_20260605_codex_v197`
- SHA:
  `d1cb225dc213676810fcbbc864daa48a662d3b83e8aa81a4a45b92ee929860d1`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v197_projection_dense16_tile_stats_focus_20260605_codex`
- Local check:
  `cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed with existing warnings.
- Cross build:
  `cross build --release --target aarch64-unknown-linux-musl -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed with existing warnings.

Change:

- Added a safe dense-16 tile-stat specialization for
  `append_sampled_tag_tile_seed_rois`.
- The first explicit `std::arch::aarch64` NEON version was rejected by the
  release build because this target is compiled with `-F unsafe-code`.
- The retained implementation is safe Rust and only activates for full-frame
  dense `16x16`, sample-step-1 tiles; otherwise it falls back to the original
  generic path.

v197 dense-tile focus result:

| Still | Total | Projection | Seed | Candidate | Fast | Micro | IDs | Appended |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| `cap001` | `6.341 ms` | `3.284 ms` | `1.796 ms` | `0.238 ms` | `0.326 ms` | `0.795 ms` | `17;21;25` | 1 |
| `cap002` | `6.109 ms` | `3.339 ms` | `1.810 ms` | `0.242 ms` | `0.779 ms` | `0.334 ms` | `0;22;26;27;28` | 1 |
| `cap016` | `5.731 ms` | `2.817 ms` | `1.832 ms` | `0.175 ms` | `0.335 ms` | `0.347 ms` | none | 0 |
| `c3` | `5.588 ms` | `3.092 ms` | `1.790 ms` | `0.152 ms` | `0.395 ms` | `0.618 ms` | `3;4` | 0 |
| `j3` | `9.389 ms` | `3.672 ms` | `2.528 ms` | `0.264 ms` | `0.279 ms` | `0.450 ms` | `26;27` | 0 |
| `j4` | `7.580 ms` | `3.232 ms` | `2.315 ms` | `0.257 ms` | `0.276 ms` | `0.248 ms` | `8;9;11` | 0 |

Comparison to v196 dense sanity on the two useful additions:

| Still | v196 seed | v197 seed | v196 total | v197 total | Quality |
| --- | ---: | ---: | ---: | ---: | --- |
| `cap001` | `2.454 ms` | `1.811 ms` | `6.960 ms` | `6.358 ms` | keeps ID25 |
| `cap002` | `2.604 ms` | `1.786 ms` | `7.078 ms` | `6.293 ms` | keeps ID0 |

Decision:

- v197 is real progress on the measured seed bottleneck: it preserves the dense
  tile detections and cuts seed cost by roughly `0.6-0.8 ms` on the two useful
  recovery cases.
- It is still not good enough for the goal. Focus stills remain above `5 ms`,
  and no-add stills still pay a dense seed pass.
- Next target should be a cheap pre-seed guard or a further safe fused tile-stat
  implementation. Explicit NEON intrinsics are not directly available under the
  current `-F unsafe-code` policy.

v198-v199 dense tile-row follow-up:

- v198 binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_tile_row_dense16_20260605_codex_v198`
- v198 SHA:
  `e35598ecb0edf7ce566e5cf49a956ce0a0b2ca81ebc2c13f9bee0a61a4957bed`
- v198 outputs:
  - single focus:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v198_projection_tile_row_dense16_focus_20260605_codex`
  - repeat focus:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v198_projection_tile_row_dense16_focus_repeat5_20260605_codex`
- Config: same projection add-rescue settings as v197, but dense `16x16`
  tile stats are accumulated by tile row rather than tile-by-tile.
- Local check:
  `cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed with existing warnings.
- Cross build:
  `cross build --release --target aarch64-unknown-linux-musl -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed with existing warnings.

v198 single focus:

| Still | Total | Projection | Seed | IDs | Appended |
| --- | ---: | ---: | ---: | --- | ---: |
| `cap001` | `6.673 ms` | `2.934 ms` | `1.361 ms` | `17;21;25` | 1 |
| `cap002` | `5.886 ms` | `2.964 ms` | `1.436 ms` | `0;22;26;27;28` | 1 |
| `cap016` | `5.100 ms` | `2.296 ms` | `1.310 ms` | none | 0 |
| `c3` | `5.653 ms` | `2.916 ms` | `1.533 ms` | `3;4` | 0 |
| `j3` | `7.770 ms` | `2.740 ms` | `1.774 ms` | `26;27` | 0 |
| `j4` | `7.090 ms` | `2.648 ms` | `1.743 ms` | `8;9;11` | 0 |

v198 repeat-5 averages:

| Still | Avg total | Max total | Avg projection | Avg seed | IDs |
| --- | ---: | ---: | ---: | ---: | --- |
| `cap001` | `5.958 ms` | `6.032 ms` | `2.842 ms` | `1.366 ms` | `17;21;25` |
| `cap002` | `6.888 ms` | `10.263 ms` | `2.614 ms` | `1.392 ms` | `0;22;26;27;28` |
| `cap016` | `5.032 ms` | `5.092 ms` | `2.294 ms` | `1.322 ms` | none |
| `c3` | `5.163 ms` | `5.197 ms` | `2.640 ms` | `1.334 ms` | `3;4` |
| `j3` | `7.152 ms` | `7.359 ms` | `2.994 ms` | `1.857 ms` | `26;27` |
| `j4` | `7.189 ms` | `7.252 ms` | `2.698 ms` | `1.744 ms` | `8;9;11` |

v199 binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_fixed16_reduce_20260605_codex_v199`
- SHA:
  `f3c935a8b549602eb4cea3f05dea635120c65b77805c8d33f69f7959e1509f4d`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v199_projection_fixed16_reduce_focus_repeat5_20260605_codex`
- Change: replaced the chunk iterator reduction inside the v198 tile-row pass
  with an explicit fixed 16-byte reducer.

v199 repeat-5 averages:

| Still | Avg total | Max total | Avg projection | Avg seed | IDs |
| --- | ---: | ---: | ---: | ---: | --- |
| `cap001` | `5.976 ms` | `6.183 ms` | `2.900 ms` | `1.384 ms` | `17;21;25` |
| `cap002` | `6.895 ms` | `8.062 ms` | `2.845 ms` | `1.460 ms` | `0;22;26;27;28` |
| `cap016` | `5.338 ms` | `6.926 ms` | `2.335 ms` | `1.326 ms` | none |
| `c3` | `5.166 ms` | `5.230 ms` | `2.641 ms` | `1.334 ms` | `3;4` |
| `j3` | `7.383 ms` | `7.963 ms` | `3.025 ms` | `1.894 ms` | `26;27` |
| `j4` | `7.048 ms` | `7.230 ms` | `2.700 ms` | `1.766 ms` | `8;9;11` |

Decision:

- v198 is the better dense tile-stat diagnostic path. It keeps the useful
  `cap001` ID25 and `cap002` ID0 recoveries while reducing seed time below v197.
- v199 did not improve average behavior and made several tails worse, so the
  fixed 16-byte reducer was reverted from the worktree.
- Remaining problem is no longer just seed implementation overhead:
  - `j3` still has high base detector cost before projection.
  - no-add stills still pay projection seed/refine work.
  - a production path still needs a safe trigger/guard or a deeper main-path
    fix, not just more dense tile-stat micro-optimization.

v200 projection trigger guard:

- v200 binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_trigger_guard_20260605_codex_v200`
- SHA:
  `2883b37a9a77d5c384e6a6fbcedf33e8673b8dd23a9235b437bf91f265584b39`
- Local check:
  `cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed with existing warnings.
- Cross build:
  `cross build --release --target aarch64-unknown-linux-musl -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed with existing warnings.

Change:

- Added env-gated projection trigger guard:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MODE=mid_roi_window`.
- Default behavior is unchanged unless the env var is set.
- Default guard window:
  - detections `2..=4`
  - component ROIs `8..=12`
  - main component count minimum `0`
- Tunable envs:
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MIN_DETECTIONS`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MAX_DETECTIONS`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MIN_COMPONENT_ROIS`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MAX_COMPONENT_ROIS`
  - `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MIN_MAIN_COMPONENTS`

Focused v200 config:

- Same projection config as v198, with:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MODE=mid_roi_window`.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v200_projection_trigger_guard_focus_repeat5_20260605_codex`

Focused repeat-5 averages:

| Still | Avg total | Max total | Avg projection | Avg seed | Triggers | IDs |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| `cap001` | `6.000 ms` | `6.252 ms` | `2.893 ms` | `1.400 ms` | `5/5` | `17;21;25` |
| `cap002` | `5.412 ms` | `5.638 ms` | `2.514 ms` | `1.398 ms` | `5/5` | `0;22;26;27;28` |
| `cap016` | `2.739 ms` | `2.817 ms` | `0.000 ms` | `0.000 ms` | `0/5` | none |
| `c3` | `2.550 ms` | `2.564 ms` | `0.000 ms` | `0.000 ms` | `0/5` | `3;4` |
| `j3` | `4.023 ms` | `4.178 ms` | `0.000 ms` | `0.000 ms` | `0/5` | `26;27` |
| `j4` | `5.215 ms` | `7.235 ms` | `0.000 ms` | `0.000 ms` | `0/5` | `8;9;11` |

Decision from focused set:

- The guard preserves the two useful projection recoveries (`cap001` ID25 and
  `cap002` ID0).
- It skips every known no-add focused still and removes their projection seed
  cost.
- This is the first diagnostic path in this series that brings several no-add
  stills under `5 ms`, but `cap001`, `cap002`, and `j4` still exceed the max
  target in repeat testing.

Diagnostic universal gate:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v200_projection_trigger_guard_diag_20260605_codex`
- Date UTC: `2026-06-05T02:07:17Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_trigger_guard_20260605_codex_v200 --profile cm5-universal-3000 --disable-weak-rescue`
- `RAYON_NUM_THREADS=4`
- `--allow-diagnostic --no-fail`
- Same projection envs as focused run, including
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MODE=mid_roi_window`.

Universal diagnostic metrics:

| Scope | Avg | P50 | P90 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| combined | `2.805 ms` | `2.773 ms` | `3.014 ms` | `3.181 ms` | `4.495 ms` | `8.240 ms` |
| robot | `2.824 ms` | `2.777 ms` | `3.014 ms` | `3.165 ms` | `4.217 ms` | `8.240 ms` |
| stills | `2.223 ms` | `2.198 ms` | `3.338 ms` | `4.379 ms` | `5.843 ms` | `5.843 ms` |

Universal diagnostic counts:

- combined frames: `2110`
- robot frames: `2042`
- robot detections: `2999`
- still frames: `68`
- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/ID_MISMATCH/OTHER:
  `1/67/0/0/0/0/0`

Worst diagnostic stills:

| Still | Total | IDs/count |
| --- | ---: | --- |
| `cap001` | `5.843 ms` | 3 detections |
| `cap002` | `5.605 ms` | 5 detections |
| `j5` | `4.425 ms` | 1 detection |
| `j4` | `4.379 ms` | 3 detections |
| `j3` | `3.993 ms` | 2 detections |

Decision:

- v200 is not a production candidate. It was run as a diagnostic with
  `--disable-weak-rescue`, and the robot path is much slower than v113:
  robot avg/P50/P95/max `2.824/2.777/3.165/8.240 ms`, with `2999`
  detections.
- Still timing moved in the right direction: still P95/max
  `4.379/5.843 ms`, and focused no-add stills avoid projection cost.
- Quality remains far from the goal. The guard reduces wasted rescue work; it
  does not solve the underlying missed-tag problem.
- Next production-aligned work should either:
  - integrate the guard idea into the existing fast production path without
    slowing robot video; or
  - fix the main detector’s mask/ROI failure class so projection rescue is not
    needed for most stills.

## 2026-06-05 - v201 NEON guarded projection check

Binary:
`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_trigger_guard_neon_20260605_codex_v201`

SHA256:
`c668c9122265d0557f0442bd802cb552f753f6d14362931c774e273ae4743885`

Build:
`cross build --release --target aarch64-unknown-linux-musl -p eidos-benches --bin video_aruco_component_prefilter --features rayon,neon`

Production-comparable universal gate:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v201_neon_default_20260605_codex`

| Scope | Avg | P50 | P90 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| combined | `1.493 ms` | `1.060 ms` | `1.981 ms` | `3.095 ms` | `9.578 ms` | `14.273 ms` |
| robot | `1.360 ms` | `1.050 ms` | `1.809 ms` | `2.219 ms` | `8.736 ms` | `13.995 ms` |
| stills | `5.475 ms` | `5.309 ms` | `9.618 ms` | `10.594 ms` | `14.273 ms` | `14.273 ms` |

Production counts:

- robot detections: `3018`
- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/ID_MISMATCH/OTHER:
  `58/6/4/0/0/0/0`
- still quality failures: `10`

Guarded diagnostic universal gate, weak rescue disabled:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v201_neon_guard_diag_20260605_codex`

| Scope | Avg | P50 | P90 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| combined | `1.034 ms` | `0.994 ms` | `1.251 ms` | `1.407 ms` | `1.755 ms` | `6.035 ms` |
| robot | `1.037 ms` | `0.997 ms` | `1.250 ms` | `1.405 ms` | `1.734 ms` | `4.492 ms` |
| stills | `0.972 ms` | `0.796 ms` | `1.355 ms` | `1.950 ms` | `6.035 ms` | `6.035 ms` |

Diagnostic counts:

- robot detections: `2999`
- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/ID_MISMATCH/OTHER:
  `1/67/0/0/0/0/0`

Decision:

- v201 is not the new best production detector. Its production-comparable run
  keeps robot detections at `3018`, but still quality regresses versus v113 and
  max latency remains far above the sub-5 ms goal.
- The NEON diagnostic run is useful evidence only: with weak rescue disabled,
  the replacement path hits robot max `4.492 ms` and combined avg/P50
  `1.034/0.994 ms`, but still quality collapses.
- v113 remains the best production-shaped detector. v201 shows a plausible
  speed envelope for replacing weak rescue, but it does not yet replace weak
  rescue quality.

## 2026-06-05 - projection merge/skip production-shape probes

Purpose:

- Test whether projection add-rescue can safely replace a subset of full weak
  trace by adding enough unique IDs before weak rescue to satisfy
  `--weak-rescue-skip-full-min-unique-ids 29`.
- Keep weak rescue enabled and run the full universal gate. These are candidate
  experiments, not accepted production detector results.

v113 unique-skip-only control:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diffid_dedup_profile_neon_20260604_codex_v113`
- sha256:
  `f612eebf0e10dc1fb8d1db663f231fe67e20c60158efd34847b2de2ec3f2e613`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v113_skip_full_unique29_20260605_codex`
- extra args:
  `--weak-rescue-skip-full-min-unique-ids 29`

| Scope | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| combined | `1.488 ms` | `1.047 ms` | `3.043 ms` | `16.703 ms` |
| robot | `1.350 ms` | `1.040 ms` | `2.165 ms` | `16.703 ms` |
| stills | `5.650 ms` | `5.307 ms` | `11.029 ms` | `13.279 ms` |

Result:

- robot detections: `3018`
- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/ID_MISMATCH/OTHER:
  `58/6/4/0/0/0/0`
- no quality improvement and no meaningful tail reduction.

v201 projection + unique skip, unguarded merge:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_trigger_guard_neon_20260605_codex_v201`
- sha256:
  `c668c9122265d0557f0442bd802cb552f753f6d14362931c774e273ae4743885`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v201_projection_guard_add_skip_unique29_20260605_codex`
- key env:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE=1`,
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MODE=mid_roi_window`
- extra args:
  `--weak-rescue-skip-full-min-unique-ids 29`

| Scope | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| combined | `1.502 ms` | `1.064 ms` | `3.164 ms` | `14.032 ms` |
| robot | `1.363 ms` | `1.056 ms` | `2.173 ms` | `13.503 ms` |
| stills | `5.652 ms` | `5.483 ms` | `11.890 ms` | `14.032 ms` |

Result:

- robot detections: `3018`
- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/ID_MISMATCH/OTHER:
  `58/5/4/0/1/0/0`
- `cap002` recovers to OK, but `cap001` regresses to `LOW_UNIQUE`
  (`30` detections, `29` unique, repeated distinct `5`).
- Interpretation: adding projection detections before full weak trace can poison
  final dedup/quality when projection is partial and full trace still runs.

v202 projection merge-only-if-skip experiment:

- source change: when
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MERGE_ONLY_IF_SKIPS_FULL=1` is set,
  projection additions are merged only if the postprocessed candidate would
  satisfy the active full-trace skip rule and increase unique IDs.
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_merge_guard_neon_20260605_codex_v202`
- sha256:
  `da2179ebc99afd685ce7d1419e0091c3493ef1b3ab394974a4cc767206292a0e`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v202_projection_merge_only_skip_unique29_20260605_codex`

| Scope | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| combined | `1.497 ms` | `1.066 ms` | `3.248 ms` | `14.607 ms` |
| robot | `1.357 ms` | `1.057 ms` | `2.133 ms` | `13.726 ms` |
| stills | `5.703 ms` | `5.488 ms` | `11.882 ms` | `14.607 ms` |

Result:

- robot detections: `3018`
- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/ID_MISMATCH/OTHER:
  `58/6/4/0/0/0/0`
- `cap001` no longer regresses, but `cap002` also no longer recovers.

Decision:

- None of these are production improvements.
- The next useful probe is narrower: inspect `cap002` projection candidate merge
  versus postprocess/dedup to learn why the guarded candidate does not satisfy
  the unique-skip rule even though the unguarded path can make `cap002` OK.
- Projection cannot be merged add-only in front of full weak trace without a
  quality-aware acceptance rule. The current acceptance rule is too strict; the
  unguarded rule is too loose.

## 2026-06-05 - v203 projection merge diagnostic and exact-4 trigger

Binary:
`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_merge_diag_neon_20260605_codex_v203`

SHA256:
`4022bd4c0236dd9f44d1e0899565d6b632751f85667d7a6e99e9b2eeed0e86fa`

Source change:

- Added `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MERGE_CSV` diagnostic rows.
- The row compares pre-projection detections, projection-only detections,
  postprocessed candidate detections, final detections, and the skip/merge
  booleans.

Focused diagnostic:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/direct_v203_projection_merge_diag_cap001_cap002_20260605_codex`

| Still | Total | Before IDs | Projection IDs | Candidate IDs | Candidate skip full | Merged | Final |
| --- | ---: | --- | --- | --- | ---: | ---: | --- |
| `cap001` | `13.358 ms` | `17;21` | `25` | `17;21;25` | `0` | `0` | 30 detections |
| `cap002` | `13.078 ms` | `22;26;27;28` | `0` | `0;22;26;27;28` | `0` | `0` | 29 detections |

Interpretation:

- The v202 merge-only-if-skip rule was too strict. It rejected `cap002` because
  projection only lifts the pre-weak state from 4 to 5 unique IDs; it cannot
  satisfy the 29-ID full-skip rule by itself.
- The v201 unguarded merge was too loose. It allowed the 2-detection `cap001`
  case to merge projection before full weak trace and poisoned final dedup.

Exact-4 trigger full universal gate:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v203_projection_exact4_trigger_20260605_codex`

Key env:

- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE=1`
- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MIN_EXISTING=4`
- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_EXISTING=4`
- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MODE=mid_roi_window`
- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MIN_DETECTIONS=4`
- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MAX_DETECTIONS=4`

| Scope | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| combined | `1.493 ms` | `1.066 ms` | `2.966 ms` | `14.031 ms` |
| robot | `1.356 ms` | `1.056 ms` | `2.142 ms` | `13.169 ms` |
| stills | `5.616 ms` | `5.359 ms` | `11.040 ms` | `14.031 ms` |

Counts:

- robot detections: `3018`
- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/ID_MISMATCH/OTHER:
  `59/5/4/0/0/0/0`
- still failures: `9`

Decision:

- Exact-4 projection trigger is a real quality improvement: it recovers
  `cap002` ID0 without damaging `cap001`.
- It is not a timing solution. The still tail is still broad weak trace:
  `cap002` `14.031 ms`, `j3` `13.477 ms`, `j4` `11.705 ms`.
- Keep it as a candidate quality gate, but the next latency work must attack
  giant-sheet full weak trace directly.

Parallel/trim follow-ups:

1. Exact-4 projection plus explicit weak full-trace parallelism:

   - output:
     `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v203_exact4_parallel_full_trace_20260605_codex`
   - extra args:
     `--roi-quad-workers 4 --roi-quads-parallel-lpt --weak-rescue-parallel-full-large-trace-rois`

   | Scope | Avg | P50 | P95 | Max |
   | --- | ---: | ---: | ---: | ---: |
   | combined | `1.501 ms` | `1.070 ms` | `2.967 ms` | `16.141 ms` |
   | robot | `1.365 ms` | `1.060 ms` | `2.259 ms` | `12.564 ms` |
   | stills | `5.562 ms` | `5.379 ms` | `11.112 ms` | `16.141 ms` |

   Result: quality stayed `59/5/4/0/0/0/0`, but `j3` worsened to
   `16.141 ms`. Reject as a tail fix.

2. Exact-4 projection plus frame-like weak ROI trimming:

   - output:
     `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v203_exact4_trim_frame_rois_20260605_codex`
   - extra args:
     `--weak-rescue-trim-frame-rois`

   | Scope | Avg | P50 | P95 | Max |
   | --- | ---: | ---: | ---: | ---: |
   | combined | `1.495 ms` | `1.066 ms` | `3.057 ms` | `14.309 ms` |
   | robot | `1.360 ms` | `1.056 ms` | `2.136 ms` | `14.309 ms` |
   | stills | `5.566 ms` | `5.416 ms` | `11.744 ms` | `14.068 ms` |

   Result: quality stayed `59/5/4/0/0/0/0`, but still P95/max did not improve.
   Reject as a tail fix.

Decision:

- Explicitly raising ROI workers/LPT does not solve the weak-trace tail.
- Existing frame-like ROI trimming does not solve the weak-trace tail.
- The remaining latency work needs a new bounded local extraction path for
  giant sheets, not more broad weak trace scheduling.

## 2026-06-05 v203/v204 weak trace tail deep timing and cap/crop sweep

Current best production-comparable quality candidate remains:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_merge_diag_neon_20260605_codex_v203`
- sha256:
  `4022bd4c0236dd9f44d1e0899565d6b632751f85667d7a6e99e9b2eeed0e86fa`
- profile: `cm5-universal-3000`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v203_projection_exact4_trigger_20260605_codex`

Deep timing output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v203_exact4_deep_slow_stills_20260605_codex`

Dominant slow-still stage:

| Label | Total | Trigger | Primary mask+CCL+ROI+quads | Decode/post | Weak rescue | Weak trace area | Max weak trace ROI |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| `j3` | `13.663 ms` | `bright_board_cluster` | `1.258 ms` | `12.405 ms` | `12.261 ms` | `1,351,680` | `675,840` |
| `cap002` | `12.276 ms` | `tile_roi_sheet` | `1.086 ms` | `11.189 ms` | `8.669 ms` | `921,600` | `921,600` |
| `c3` | `8.087 ms` | `sparse_tile_roi_sheet` | `0.946 ms` | `7.140 ms` | `6.974 ms` | `1,013,760` | `506,880` |
| `cap001` | `10.104 ms` | `bright_board_cluster` | `1.306 ms` | `8.796 ms` | `8.529 ms` | `1,013,760` | `506,880` |
| `j4` | `14.026 ms` | `many_fragment` | `1.780 ms` | `12.244 ms` | `12.007 ms` | `414,471` | `21,756` |

Interpretation:

- The slow tail is not mask prep or primary CCL. Those are generally sub-ms to
  about `1.8 ms` even on the bad stills.
- The slow tail is broad weak rescue inside `decode_post`, especially tracing
  huge rescue regions. Several hard stills trace half-frame or full-frame
  equivalent areas to recover real detections.
- `cap002` is the clearest example: the production-quality result depends on a
  `tile_roi_sheet` full-frame trace ROI (`921,600 px`). Simple caps remove real
  evidence.

Rejected tail controls:

| Variant | Output | Still quality | Combined Avg/P50/P95/Max | Robot Avg/P50/P95/Max | Stills Avg/P50/P95/Max | Decision |
| --- | --- | --- | --- | --- | --- | --- |
| Trace budget, `2500 us`, `256x160`, geometry rank | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v203_exact4_trace_budget_2500_geom_20260605_codex` | `38/30/0` | `1.783/1.055/3.588/35.366 ms` | `1.504/1.047/2.191/35.366 ms` | `10.154/8.099/22.339/33.459 ms` | Reject: worse quality and much worse tail. |
| Full trace area cap `250k` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v203_exact4_full_trace_cap_250k_20260605_codex` | `41/25/2` | `1.406/1.068/2.813/11.970 ms` | `1.319/1.058/2.138/10.353 ms` | `4.023/3.339/8.827/11.970 ms` | Reject: proves source of cost but removes real recall. |
| Full trace area cap `700k` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v203_exact4_full_trace_cap_700k_20260605_codex` | `55/9/4` | `1.474/1.066/3.004/12.950 ms` | `1.349/1.056/2.112/11.325 ms` | `5.237/4.757/10.233/12.950 ms` | Reject: still loses `cap002/cap012/cap021`. |
| Full trace area cap `950k` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v203_exact4_full_trace_cap_950k_20260605_codex` | `59/5/4` | `1.498/1.068/2.853/16.163 ms` | `1.363/1.060/2.153/16.163 ms` | `5.544/5.339/11.532/13.164 ms` | Reject: preserves quality but does not bound robot/still max. |

v204 decoded-crop kind gate:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_decoded_crop_kind_gate_neon_20260605_codex_v204`
- sha256:
  `90c02a51df25b9fea9a6e84d07a041cab82cc2dc0a2069b6bca84994f903cf07`
- source change: `EIDOS_WEAK_RESCUE_DECODED_BBOX_CROP_KINDS` and
  `EIDOS_WEAK_RESCUE_DECODED_BAND_CROP_KINDS` allow crop experiments to be
  scoped by `WeakRescueKind::name()`.

Rejected crop gates:

| Variant | Output | Still quality | Combined Avg/P50/P95/Max | Robot Avg/P50/P95/Max | Stills Avg/P50/P95/Max | Decision |
| --- | --- | --- | --- | --- | --- | --- |
| bbox crop only `bright_board_cluster` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v204_exact4_bbox_crop_bright_cluster_20260605_codex` | `59/5/4` | `1.514/1.067/3.224/16.375 ms` | `1.375/1.058/2.265/14.268 ms` | `5.676/5.375/11.936/16.375 ms` | Reject: quality unchanged, still max worse. |
| bbox crop only `tile_roi_sheet` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v204_exact4_bbox_crop_tile_roi_sheet_20260605_codex` | `50/14/4` | `1.486/1.064/2.826/14.175 ms` | `1.353/1.054/2.167/14.175 ms` | `5.462/5.139/10.803/13.425 ms` | Reject: `cap002` survives but broad still quality regresses. |

Decision:

- Keep v203 exact-4 projection trigger as the best quality/speed candidate for
  now.
- Do not accept cap/budget/crop variants tested here. They prove that giant
  weak trace is the cost center, but they either remove real detections or fail
  to reduce max latency.
- Next meaningful work should replace giant weak rescue tracing with a bounded
  local evidence extractor. The extractor has to recover real quads/corners from
  large weak regions without scanning the whole ROI as one contour problem.

## 2026-06-05 focused bad-frame radical sweep

Focused labels:

- `cap002`: full-frame `tile_roi_sheet` trace case.
- `j3`: `bright_board_cluster` giant trace case.
- `j4`: `many_fragment` many-small-ROI case.
- `cap001`: bright-board giant trace case that is sensitive to poisoned
  shortcuts.
- `c3`: quality-failing sparse sheet case.

Binary/profile/env:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_merge_diag_neon_20260605_codex_v203`
- sha256:
  `4022bd4c0236dd9f44d1e0899565d6b632751f85667d7a6e99e9b2eeed0e86fa`
- profile: `cm5-universal-3000`
- exact-4 projection env: same as
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v203_projection_exact4_trigger_20260605_codex`

### Contour/split/parallel focused sweep

Output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v203_radical_sweep_20260605_codex`

Key results:

- Alternate contour algorithms did not produce a stable improvement:
  - `component-external` kept IDs but worsened `j3` full-gate max earlier and
    focused `cap001/c3` timing here.
  - `raster-boundary` improved focused `j3`/`c3` slightly but worsened
    `cap002`, so it is not a clean global replacement.
- Geometric split is bad:
  - `split_grid_256x160` made `cap002` `21.351 ms`, `j3` `23.866 ms`, and
    dropped `cap001` to `23` detections and `c3` to `14`.
  - `split_grid_192x128` dropped `cap002` to `25`, `j3` to `26`,
    `cap001` to `22`, and `c3` to `8`.
- Existing parallel paths did not fix the single-giant-ROI problem:
  - `parallel_full` kept IDs but left `cap002` `12.880 ms` and `j3`
    `14.947 ms`.
  - `parallel_compact_split` kept IDs but left `cap002` `13.548 ms` and `j3`
    `14.804 ms`.

Decision:

- Reject exposed contour/split/parallel knobs as production fixes.
- Geometric splitting destroys corner/decode continuity and increases work.
- Existing parallel options are not enough because the worst case is a single
  giant weak trace job, not just many independent ROIs.

### Internal active-tile split focused sweep

Output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v203_internal_active_tile_split_20260605_codex`

Tested `--large-roi-split-area 40000` with active tiles `160`, `128`, `96`,
`192`, no-merge, and raster-boundary combo.

Key results:

- `active_tile_160`: `cap002` still `13.034 ms`, `j3` worsened to
  `17.567 ms`, `j4` dropped to `29`.
- `active_tile_128`: `j3` worsened to `20.020 ms`, `j4` dropped to `29`.
- `active_tile_128_no_merge`: quality collapses on all focused hard stills.
- `active_tile_128_raster`: keeps `cap002` but `j3` `17.965 ms` and `j4`
  `29`.

Decision:

- Reject internal active-tile splitting as currently wired. It avoids some empty
  space but creates more trace work and can cut through tags.

### Weak mask/proposal focused sweep

Output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v203_weak_mask_threshold_sweep_20260605_codex`

Key results:

- Smaller/positive weak masks can reduce some costs but are not global:
  - `weak_r7_o2`: `c3` drops to `6.069 ms`, but `cap001` drops to `13`
    detections and `c3` only gets `9`.
  - `weak_r9_o4`: same failure class: `cap001` `13`, `c3` `9`.
- Bigger masks preserve some board cases but do not improve the giant trace
  enough.
- Proposal swaps are not sufficient:
  - `default_proposal` makes `cap002` fast-ish (`10.589 ms`) by dropping it to
    `13` detections.
  - `force_tile_proposal` keeps `cap002` but drops `c3` to `14`.

Decision:

- Reject global weak mask/proposal swaps. They trade off the bad frames against
  each other and are not one-detector-safe.

### Preprocess focused sweep

Output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v203_preprocess_sweep_20260605_codex`

Key results:

- `equalize` and `clahe*` are fast only because they miss almost everything:
  - `equalize`: `cap002` `3`, `j3` `2`, `j4` `0`, `cap001` `1`, `c3` `2`.
  - `clahe16`: `cap002` `2`, `j3` `2`, `j4` `25`, `cap001` `1`, `c3` `6`.
- `minmax` keeps some quality but is slower on several hard cases:
  - `cap002` `17.920 ms`, `j4` `20.218 ms`, `cap001` `16.384 ms`.
- No-weak preprocess variants confirm preprocessing alone does not replace weak
  rescue.

Decision:

- Reject current global histogram/CLAHE preprocessing as a production path.
- Preprocessing may still be useful as a cheap feature generator or diagnostic
  mask, but not as the input image for the current detector profile.

Implementation implication:

- The next code change should not be another global setting sweep.
- The missing primitive is a real parallel/local replacement for **one giant
  weak trace ROI**:
  1. Build the weak mask once.
  2. Partition the giant ROI into overlapping work units that do not cut tag
     evidence destructively.
  3. Process those work units in parallel.
  4. Decode and dedupe through the normal quad/corner path.
  5. Fall back only when the bounded path fails, and account for that cost.

### v205 overlap-strip parallel trace probe

Source change:

- Added diagnostic CLI flag:
  `--weak-rescue-parallel-overlap-split-large-trace-rois`.
- The flag reuses `--large-roi-split-area`, `--large-roi-split-tile`, and
  `--large-roi-split-pad`.
- Instead of grid tiles, it splits a giant full-trace ROI into overlapping
  full-height strips and routes those strips through the existing parallel
  compact-runs quad worker. Final quads still go through normal decode/dedupe.

Binary:
`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_overlap_split_neon_20260605_codex_v205`

SHA:
`07ae9d7a7541456d79bef991a6e9643b7f8991da4d80fe092f288a909f47c2d4`

Local verification:
`cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
passed with existing warnings.

Focused output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v205_overlap_strip_sweep_20260605_codex`

Focused results:

| Variant | cap002 | j3 | j4 | cap001 | c3 | Decision |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| baseline | `30 / 12.981 ms` | `30 / 15.602 ms` | `30 / 11.790 ms` | `30 / 10.267 ms` | `19 / 8.001 ms` | Reference. |
| strip `640`, overlap `256` | `30 / 15.164 ms` | `30 / 24.329 ms` | `29 / 19.018 ms` | `30 / 16.435 ms` | `19 / 15.551 ms` | Reject. |
| strip `512`, overlap `256` | `30 / 16.272 ms` | `30 / 22.094 ms` | `29 / 18.567 ms` | `30 / 16.791 ms` | `19 / 13.287 ms` | Reject. |
| strip `512`, overlap `192` | `30 / 17.263 ms` | `30 / 20.880 ms` | `29 / 19.938 ms` | `30 / 14.739 ms` | `19 / 14.865 ms` | Reject. |
| strip `384`, overlap `192` | `30 / 18.229 ms` | `30 / 24.517 ms` | `29 / 22.758 ms` | `30 / 16.729 ms` | `19 / 18.258 ms` | Reject. |
| strip `768`, overlap `256` | `30 / 13.177 ms` | `30 / 16.927 ms` | `29 / 16.290 ms` | `30 / 11.731 ms` | `19 / 10.037 ms` | Reject. |

Decision:

- Reject overlap-strip splitting. It preserves most IDs but duplicates too much
  contour work, worsens the focused slow frames, and drops `j4` to `29`.
- Do not full-gate v205; focused promotion criteria failed.

### Component partition proxy

Focused output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v203_disable_merge_component_probe_20260605_codex`

Proxy tested `--weak-rescue-disable-merge`, with and without parallel/raster
variants, to see whether pre-merge component ROIs can replace the giant merged
trace ROI.

Key result:

- `disable_merge_parallel` makes `c3` faster (`19 / 6.025 ms`) and `j4`
  slightly faster (`30 / 11.643 ms`), but `cap002` drops to `28` and worsens to
  `22.018 ms`.

Decision:

- Raw pre-merge component ROIs are not enough. The next component-based attempt
  would need overlap/neighbor grouping around components or a real component
  contour extractor, not simply disabling merge.

### ROI bloat, component-project, and lattice follow-ups

Date: `2026-06-05T03:10:45Z`

Binary:
`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_merge_diag_neon_20260605_codex_v203`

SHA:
`4022bd4c0236dd9f44d1e0899565d6b632751f85667d7a6e99e9b2eeed0e86fa`

Profile/env:

- `cm5-universal-3000`
- `RAYON_NUM_THREADS=4`
- exact-4 projection trigger:
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE=1`,
  `MIN_EXISTING=4`, `MAX_EXISTING=4`,
  `TRIGGER_MODE=mid_roi_window`, trigger detections `4..4`.

Focused labels:
`cap002`, `j3`, `j4`, `cap001`, `c3`.

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v203_roi_bloat_sweep_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v203_component_project_trace_sweep_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v203_component_project_trace_forcediagnostic_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v203_detection_lattice_sweep_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v203_lattice_skipfull_sweep_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v203_projection_trigger_sweep_20260605_codex`

Key findings:

- `--roi-merge-max-bloat-x100` did not reduce the giant-sheet cost. Bloat caps
  `150`, `200`, `300`, `500`, `800`, `1000` preserved focused IDs, but
  `cap002` stayed around `30-32 ms` in this focused run and `j3/j4/cap001`
  stayed in the same broad tail class. Varying weak rescue merge gap did not
  fix it either.
- Existing component-projected trace ROIs are not enough:
  - With production-like skip threshold `29`, timings were still full-trace
    shaped: `cap002` `30.860-35.166 ms`, `j3` `14.296-16.817 ms`, `j4`
    `11.725-13.699 ms`, `cap001` `9.512-12.338 ms`, `c3` `8.008-15.776 ms`.
  - Forced diagnostic skip threshold `1` proved partial signal but not enough
    quality: `j3` only `5-14` IDs depending on projection scale, `cap001`
    `16-30`, and `cap002` still near `30 ms` with `29` IDs missing ID `0`.
- Detection-lattice direct is useful for the `many_fragment` class:
  - Focused `j4` dropped from about `11.9 ms` to `1.9-2.7 ms` with all `30`
    IDs.
  - It did not solve `cap002`, `j3`, `cap001`, or `c3`; those still fell
    through to broad weak trace.
- Projection trigger variants did not unlock a safe cap002 skip:
  - Widening existing-count trigger to `3..4` or `2..4` preserved focused IDs
    but kept cap002 at `31-34 ms`.
  - `MERGE_ONLY_IF_SKIPS_FULL` with `--weak-rescue-skip-full-min-unique-ids 5`
    dropped `cap002` to only `8` IDs and still cost `25.385 ms`.

Full gate for exact-4 plus detection-lattice direct:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v203_exact4_lattice_direct_20260605_codex`
- extra arg: `--weak-rescue-detection-lattice-direct`
- counts: robot detections `3018`, still quality `57 OK / 6 LOW / 5 HIGH`
- timing:
  - combined `1.455 avg / 1.055 p50 / 2.634 p95 / 31.883 max ms`
  - robot `1.352 / 1.048 / 2.150 / 13.000`
  - stills `4.527 / 2.848 / 10.047 / 31.883`
- worst stills:
  - `cap002`: `29` IDs, missing `0`, `31.883 ms`, `LOW`
  - `j3`: `30`, `13.781 ms`, `OK`
  - `j1`: `30`, `10.548 ms`, `OK`
  - `cap001`: `30`, `10.047 ms`, `OK`

Decision:

- Reject lattice-direct as a production candidate despite better still avg/P50:
  quality regressed versus v203 exact-4 (`59/5/4` to `57/6/5`) and cap002
  became both slower and `LOW`.
- Keep the `j4` lattice result as a class-specific diagnostic: many-fragment
  stills can be bypassed cheaply with decoded-grid/lattice reasoning.
- The remaining hard problem is not ROI merge bloat or generic parallelism. It
  is giant-sheet evidence extraction for `cap002`, `j3`, and `cap001`: the next
  production-relevant change needs a bounded local evidence source that can
  recover cap002 ID `0` and the giant-board IDs without scanning one large weak
  trace ROI.

### v206 kind-gated lattice direct probe

Source change:

- Added a gate around the existing pre-weak-rescue
  `--weak-rescue-detection-lattice-direct` shortcut.
- Default behavior is unchanged.
- If `EIDOS_WEAK_RESCUE_DETECTION_LATTICE_DIRECT_KINDS` is set, the shortcut
  runs only when the current `WeakRescueKind::name()` is allowed by that list.
  This was intended to keep the `many_fragment` / `j4` win without firing the
  lattice shortcut on cap/c still classes that regressed in the broad full gate.

Verification:

- local:
  `cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed with existing warnings.
- cross:
  `CARGO_TARGET_DIR=target/v206-kind-gated-lattice-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release --target aarch64-unknown-linux-musl -p eidos-benches --bin video_aruco_component_prefilter --features rayon,neon`
  passed with existing warnings.

Corrected NEON binary:
`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_kind_gated_lattice_neon_20260605_codex_v206`

SHA:
`70d5f32f29862c5a93edb41142b398742a0ea75fe6fc0f8186a3820fd730b3d7`

Focused output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_bad_frames_v206_kind_gated_lattice_20260605_codex`

Focused exact-4 env:

- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE=1`
- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MIN_EXISTING=4`
- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_MAX_EXISTING=4`
- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MODE=mid_roi_window`
- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MIN_DETECTIONS=4`
- `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_TRIGGER_MAX_DETECTIONS=4`

Focused result:

| Variant | `j3` | `j4` | `c3` | `cap001` | `cap002` | Decision |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| baseline | `30 / 14.554 ms` | `30 / 11.660 ms` | `19 / 8.213 ms` | `30 / 9.640 ms` | `29 / 32.789 ms` | Reference. |
| broad lattice direct | `30 / 12.557 ms` | `30 / 1.869 ms` | `19 / 8.823 ms` | `30 / 9.851 ms` | `29 / 31.367 ms` | Focused `j4` win, broad full gate already rejected. |
| `many_fragment`-gated lattice direct | `30 / 12.806 ms` | `30 / 2.038 ms` | `19 / 8.270 ms` | `30 / 9.848 ms` | `29 / 31.526 ms` | Focused-positive enough to full-gate. |

Full gate:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_v206_exact4_lattice_many_fragment_20260605_codex`
- command shape:
  `--profile cm5-universal-3000 --weak-rescue-detection-lattice-direct`
- extra env:
  exact-4 projection env plus
  `EIDOS_WEAK_RESCUE_DETECTION_LATTICE_DIRECT_KINDS=many_fragment`
- counts:
  - robot detections: `3018`
  - still quality: `58 OK / 6 LOW / 4 HIGH`
- timing:
  - combined `1.491 avg / 1.055 p50 / 3.105 p95 / 31.007 max ms`
  - robot `1.350 / 1.046 / 2.211 / 14.709`
  - stills `5.748 / 5.367 / 10.408 / 31.007`
- worst stills:
  - `cap002`: `29`, missing ID `0`, `31.007 ms`, `LOW`
  - `j3`: `30`, `12.712 ms`, `OK`
  - `cap012`: `30`, `10.844 ms`, `OK`
  - `cap021`: `29`, `10.408 ms`, `OK`
  - `j2`: `30`, `10.006 ms`, `OK`

Decision:

- Reject v206 as a production candidate. It improves the focused `j4`
  many-fragment frame, but it does not preserve v203 quality (`59/5/4` becomes
  `58/6/4`) and the full-suite max regresses badly through `cap002`.
- Keep v203 exact-4 projection trigger as the best current detector.
- Keep the v206 source hook as a diagnostic/experimental control only. It is
  useful evidence that decoded-grid/lattice reasoning can eliminate one failure
  class, but the active blocker remains giant-sheet bounded extraction for
  `cap002`/`j3`/`cap001`.

### cap002 projection ID0 parameter sweep

Diagnostic output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_v206_projection_id0_param_sweep_cap002_20260605_codex`

Binary:
`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_kind_gated_lattice_neon_20260605_codex_v206`

SHA:
`70d5f32f29862c5a93edb41142b398742a0ea75fe6fc0f8186a3820fd730b3d7`

Focused result on `cap002`:

| Variant | Got | Total | Projection IDs | Projection stage `seed:candidate:fast:micro:append us` | Decision |
| --- | ---: | ---: | --- | --- | --- |
| default | `29` | `32.772 ms` | `15;14;24` | `1373:213:6976:12286:22` | Does not find ID `0`. |
| `MAX_SIDE=360` | `30` | `30.118 ms` | `15;14;12;8;21;0` | `1349:115:6399:10123:45` | Finds ID `0`, but still pays full rescue and projection refine is already too costly. |
| `MAX_SIDE=420` | `30` | `29.642 ms` | `15;14;12;13;8;21;0` | `1363:88:6483:9043:63` | Same signal as `360`; not enough to skip full rescue. |
| `deep512` | `30` | `74.014 ms` | `15;12;13;8;21;0;16;14;24` | `1343:399:27032:28508:78` | Reject: brute-force refinement explodes. |
| `scale_first` | `30` | `39.536 ms` | `14;12;15;8;0;21` | `1399:476:10073:13057:58` | Reject: finds ID `0`, too slow. |
| `base_scales` | `30` but duplicate `11` and missing `0` | `47.414 ms` | `15;13;14;11;20;5` | `1426:915:13830:16803:60` | Reject: wrong quality and too slow. |
| `component_seed` | `32` with duplicates | `40.891 ms` | `25;9;4;5;0;6;20;24;17` | `0:162:12309:15400:81` | Reject: finds ID `0` but produces duplicates and high cost. |
| `run_seed` | `29` | `20.220 ms` | `2;5;8` | `3643:67:1619:3202:30` | Reject: cheaper but misses ID `0`. |

Interpretation:

- Projection search can see the missing cap002 ID `0`; this is useful evidence.
- The current projection-add-rescue implementation is not a replacement for full
  weak rescue. Even when it finds ID `0`, it only adds a small set of IDs, so it
  cannot safely satisfy `--weak-rescue-skip-full-min-unique-ids` unless the skip
  threshold is weakened in a way that would knowingly reduce quality.
- The dominant projection cost is not seed/candidate generation; it is repeated
  fast/micro hamming refinement. This is the same speed/quality trap in a
  smaller path.
- Next work should split the problem into:
  1. cheap evidence localization for likely tag squares;
  2. very small decode/refine budgets only on the best few missing-ID candidates;
  3. a quality rule strong enough to skip full rescue only when we have enough
     unique IDs, not just one recovered ID.

### Radical still-tail experiment backlog

These are the next concrete tests. The bar for promotion is unchanged: preserve
or improve v203 quality while reducing still max, especially `cap002`, `j3`,
and `cap001`.

1. Projection candidate rank audit: trace which rank first finds each missing
   ID, then stop after the last useful rank instead of fixed `EMIT_LIMIT`.
2. Missing-ID-only projection refine: after near decode, skip all IDs already
   present and refine only unseen IDs.
3. Per-near-ID one-shot refine: cap fast+micro to one candidate per near ID and
   measure recall loss.
4. Two-pass projection refine: run fast-only first, then micro only if the
   candidate would lift the frame across the full-rescue skip threshold.
5. SIMD/NEON batch grid sampling for direct decode over multiple candidate
   quads.
6. SIMD/NEON row/column projection while building tile seeds so seed and
   candidate scoring share the same loaded bytes.
7. Integral row/column dark-run histograms for large-sheet ROI localization
   without contour tracing.
8. Coarse-to-fine local contrast pyramid: quarter-res locate, full-res decode
   only top boxes.
9. CLAHE/tile equalization probe limited to the rescue ROI, not the full frame.
10. Histogram stretch probe using percentile clipping per ROI band.
11. Sauvola/Niblack local threshold probe on hard stills only, with CCL timing.
12. Bradley integral threshold probe for dim tags, measured against cap002 and
   c-class misses.
13. Otsu-per-tile threshold map with connected tile clustering.
14. Morphological blackhat/top-hat evidence map for dim tag borders.
15. Boundary-only square finder from compact runs: infer four sides from run
   endpoints instead of tracing all foreground.
16. Suzuki contour trace on bounded sub-ROIs only, compared with current trace.
17. Split giant ROI into independent tiles and decode/trace via LPT parallel
   scheduling.
18. Early-stop parallel ROI rescue once enough unique IDs are recovered.
19. Existing-detection lattice plus missing-neighbor ROI prediction for cap
   boards, but using image evidence gates instead of board-layout assumptions.
20. ID-grid homography fit from detected corners, then image-score each missing
   cell before decode.
21. Corner heatmap from gradient sign changes, then square assembly by geometry.
22. Connected-component hole/inverse-mask pass on dim stills to recover inner
   white modules when black border is weak.
23. Packed bitmask CCL for thresholded rescue ROIs to replace byte-mask scans.
24. Decode-first rough quads: sample the 6x6/8x8 grid from approximate boxes and
   refine only when hamming is close.
25. Hard-frame classifier from cheap stats (`rois`, area, contrast, existing
   IDs) to choose one bounded rescue path instead of stacking fallbacks.
26. Per-frame work budget with quality-aware termination: stop slow rescue
   stages when they cannot reach enough new unique IDs.
27. Visual mask/overlay comparison for cap002/j3/c3 across histogram, CLAHE,
   local threshold, and current mask to pick evidence sources by image signal,
   not by inherited detector settings.

### v207-v209 weak-tile plus projection diagnostics

Purpose:

- Test whether a faster weak-tile summary path can replace the pathological
  cap002 full weak trace, then use projection only to fill the last missing ID.
- These are diagnostics, not production candidates.

Source changes:

- v207 added
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_IGNORE_WEAK_PLAN`, a diagnostic
  bypass for the pre-weak projection planner guard.
- v208 added
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_POST_WEAK`, a diagnostic
  post-weak-rescue projection hook.
- v209 added
  `EIDOS_TILE_SEED_PROJECTION_FIT_ADD_RESCUE_POST_WEAK_UNIQUE_COUNT`, so the
  post-weak diagnostic can trigger on unique ID count instead of raw duplicate
  item count.
- Default behavior is unchanged unless those env vars are set.

Local verification:

`cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
passed with existing warnings.

Diagnostics:

- v207 binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_projection_ignore_plan_neon_20260605_codex_v207`
- v207 SHA:
  `32360b64a090539f86754e679f19f31749440f34096f9ad98e57f367b6f9aa61`
- v208 binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_post_weak_projection_neon_20260605_codex_v208`
- v208 SHA:
  `edc15f6d91ba324af78f8c90090f2ba99a92a3077f53d430f1e01daa5735f4bf`
- v209 binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_post_weak_projection_unique_neon_20260605_codex_v209`
- v209 SHA:
  `91a52cf64005db2a0de4f02340155e403a1a6db06d61c43ead06cb7158d2525a`

Focused outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_v206_projection_refine_budget_sweep_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_v206_lowres_blackhat_probe_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_v206_weak_tile_summary_probe_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_v206_cap002_combo_probe_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_v207_weak_tile_projection29_ignore_plan_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_v207_weak_tile_projection29_no_window_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_v208_post_weak_projection_20260605_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_v209_post_weak_projection_unique_20260605_codex`

Key focused evidence:

| Variant | cap002 | cap001 | j3 | j4 | c3 | Decision |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| v206 projection `MAX_SIDE=420` | `30 / 27.807 ms` | `30 / 9.720 ms` | `30 / 15.111 ms` | `30 / 11.684 ms` | `19 / 8.174 ms` | Finds cap002 ID `0`, but still pays full rescue. |
| v206 projection skip-existing | `30 / 26.447 ms` | `30 / 9.723 ms` | `30 / 13.358 ms` | `30 / 11.663 ms` | `19 / 8.302 ms` | Slightly cheaper, still too slow. |
| v206 one refine per near ID | `29 / 20.770 ms` | `30 / 9.596 ms` | `30 / 13.695 ms` | `30 / 11.790 ms` | `19 / 8.423 ms` | Reject: loses cap002 ID `0`. |
| v206 low-res blackhat prefull | `29 / 39.038 ms` | `30 / 18.172 ms` | `30 / 22.319 ms` | `30 / 21.929 ms` | `19 / 15.552 ms` | Reject: slower and no quality gain. |
| v206 weak-tile `12_dense` | `29 / 8.240 ms`, IDs `0..28` | `30 / 17.121 ms` | `30 / 33.100 ms` | `29 / 25.722 ms` | `14 / 16.790 ms` | Useful cap002 signal, unacceptable global damage. |
| v206 weak-tile + lattice | `29 / 7.945 ms`, IDs `0..28` | `30 / 4.846 ms` | `30 / 31.452 ms` | `30 / 7.161 ms` | `19 / 16.860 ms` | Helps j4/cap001, still misses cap002 ID `29` and hurts j3/c3. |
| v209 weak-tile + post-weak projection unique | `29 / 15.436 ms`, IDs `0..28`, projection added `0` | `30 / 21.306 ms` | `30 / 31.775 ms` | `30 / 30.973 ms` | `14 / 16.359 ms` | Reject: projection cannot fill cap002 ID `29`. |
| v209 weak-tile + post-weak projection unique + lattice | `29 / 17.241 ms`, IDs `0..28`, projection added `0` | `30 / 4.796 ms` | `30 / 33.404 ms` | `30 / 7.207 ms` | `19 / 17.014 ms` | Reject: same cap002 miss and c3/j3 tails. |

Decision:

- Reject v207-v209 as production candidates; do not full-gate.
- Keep v203 exact-4 projection trigger as the best current detector.
- Weak-tile summary exposes a real cap002 speed/ID-set signal (`0..28` in about
  `8 ms`), but it does not recover ID `29` and it damages other classes unless
  heavily gated.
- Projection can recover cap002 ID `0` from the original exact-4 state, but it
  cannot recover ID `29` from the weak-tile near-complete state. This means
  weak-tile + projection is not the bounded replacement for giant weak trace.
- Next direction should move away from projection rescue for cap002 and toward
  a direct local evidence extractor for the missing lower/right cap002 tag or a
  bounded trace variant that preserves the ID `29` evidence while avoiding the
  full-frame contour pass.
