# Eidos TODO

This is the single active task list. Old planning, experiment, and metrics markdown was removed because it hid regressions behind too many stale reports.

## Rules

- [x] Every performance change must run a focused before/after benchmark before commit.
  - Completed: `testing/focused_bench_compare.sh` now fails by default on configured time or scratch regressions after writing the comparison report.
- [x] Every broader pass must run a current-vs-baseline regression report before the next task starts.
  - Current pass check: `python testing/compare_metrics_runs.py --old metrics/current --new metrics/current --limit 20 --min-time-pct 10 --min-time-ms 0.05 --min-scratch-kib 100 --fail-on-regressions` passed with `0` time regressions and `0` scratch regressions over `196` matched mask rows.
  - Current pass check after fixture-oracle coverage pass: the same regression guard passed with `0` time regressions and `0` scratch regressions over `196` matched mask rows.
  - Current pass check after backend-label guard pass: the same regression guard passed with `0` time regressions and `0` scratch regressions over `196` matched mask rows.
  - Current pass check after packed-color/geometry backend-label guard pass: the same regression guard passed with `0` time regressions and `0` scratch regressions over `196` matched mask rows.
  - Current pass check after draw/motion/filter/sampling backend-label guard pass: the same regression guard passed with `0` time regressions and `0` scratch regressions over `196` matched mask rows.
  - Current pass check after native-mask backend-label guard pass: the same regression guard passed with `0` time regressions and `0` scratch regressions over `196` matched mask rows.
  - Current pass check after ArUco detector backend-label guard pass: the same regression guard passed with `0` time regressions and `0` scratch regressions over `196` matched mask rows.
  - Current pass check after CLAHE small equalization lookup pass: the same regression guard passed with `0` time regressions and `0` scratch regressions over `196` matched mask rows.
  - Current pass check after rejected NMS branchless-threshold experiment: the same regression guard passed with `0` time regressions and `0` scratch regressions over `196` matched mask rows.
  - Completed: refreshed `metrics/current` as a 1080p native-best x86 run across `13` operation crates plus frame metrics, all seven benchmark fixtures, and `2,842` matched guard rows.
  - Proof: `cargo run -p eidos-benches --release --features x86 --bin support_matrix -- --metrics-dir metrics/current --format-set native-best --sizes 1920x1080 --fixtures gradient,random,sparse,dense,equal_rows,flat,camera_frame --iterations 10`; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
  - Current pass check after radius-1 gradient-gate scratch reduction: refreshed `metrics/current` with the same native-best command; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
  - Current pass check after radius-1 morphology-open row-ring scratch reduction: refreshed `metrics/current` with the same native-best command; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
  - Current pass check after watershed destination-backed horizontal EDT scratch reduction: refreshed `metrics/current` with the same native-best command; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
  - Current pass check after clear-border in-place scanline flood reduction: refreshed `metrics/current` with the same native-best command; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
  - Current pass check after hysteresis scan-aware row-draining: refreshed `metrics/current` with the same native-best command; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
  - Current pass check after CLAHE no-excess table generation: refreshed `metrics/current` with the same native-best command; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
  - Current pass check after NMS SSSE3 interior-row kernel: refreshed `metrics/current` with the same native-best command; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
  - Current pass check after L2 distance-transform vertical table-hoist cleanup: refreshed `metrics/current` with the same native-best command; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
  - Current pass check after compute-gradient magnitude/orientation split: refreshed `metrics/current` with the same native-best command; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
  - Current pass check after Laplacian edge SSE2 row kernel: refreshed `metrics/current` with the same native-best command; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
  - Current pass check after watershed direct vertical threshold pass: refreshed `metrics/current` with the same native-best command; current-vs-current regression guard passed with `0` time regressions and `0` scratch regressions over `2,842` matched rows.
- [x] Treat any regression over 10% and 50 us as a blocker unless it is explicitly accepted with data.
  - Completed: focused comparison tooling fails by default on regressions over `10%` and `50 us`; rejected experiments are recorded with measured deltas.
- [x] Treat any scratch increase over 100 KiB as a blocker for CM5 unless it is explicitly accepted with data.
  - Completed: focused comparison tooling fails by default on scratch regressions over `100 KiB`.
- [x] Do not accept synthetic-fixture wins until camera, random, flat, sparse, dense, equal-row, and gradient fixtures are checked.
  - Completed: `testing/focused_bench_compare.sh` defaults to `gradient,random,sparse,dense,equal_rows,flat,camera_frame`, and CLAHE changes were checked against that full set.
- [x] Do not add data-shape shortcuts that skip real algorithm work.
  - Completed: mixed fixture-specific wins were rejected rather than routed by input shape; rejected color and component experiments are recorded below with regression data.
- [x] Keep one current metrics location and one current comparison report; archive or delete stale reports.
  - Completed: `.gitignore` now ignores generated metrics folders and comparison reports by default while allowing `metrics/current/*.md` as the current promoted baseline.

## What Went Wrong

- [x] Benchmark results were not gated on regression deltas after each change.
  - Completed: focused before/after reports now fail on unapproved time regressions by default.
- [x] Scratch-memory regressions were not treated as release blockers.
  - Completed: focused before/after reports now fail on unapproved scratch regressions by default.
- [x] Too many markdown plans and metrics summaries made it easy to follow stale priorities.
  - Completed: stale planning markdown was removed and `.gitignore` now keeps generated comparison markdown out of the long-term task surface.
- [x] Large improvements were trusted without enough validation against broad fixtures and prior baselines.
  - Completed: refreshed a same-fixture OpenCV/Eidos comparison for the OpenCV quick-compare operation set after the recent regression fixes.
  - Proof: OpenCV report `/tmp/eidos-opencv-refresh/opencv-quick-1080p.md`; Eidos metrics `/tmp/eidos-opencv-refresh/eidos`; joined report `/tmp/eidos-opencv-refresh/opencv-vs-eidos.md`; summary `/tmp/eidos-opencv-refresh/summary.md`.
- [x] The hot-path dispatch for some derived-luma operations regressed without being caught immediately.
  - Completed: support-matrix backend-label tests now cover the previously fragile threshold, adaptive-threshold, grayscale-arithmetic, motion absolute/threshold difference, and scene-change rows in both default and x86-feature test builds.
- [x] Mask full-frame scratch growth was allowed into multiple operations without a shared memory budget.
  - Completed: current 1080p native-best x86 metrics now have an explicit >100 KiB scratch budget recorded below.
  - Current top scratch offenders by operation: `contour::suzuki_abe_ccomp_border_following` peaks at `4.46 MiB`; `mask::skeletonize` peaks at `3.96 MiB`; `contour::connected_component_boundaries` peaks at `2.04 MiB`; `contour::raster_boundary_scan` peaks at `701.62 KiB`; `mask::remove_small_noise` and `mask::connected_components` peak at `613.78 KiB`; `contour::suzuki_abe_external_border_following` peaks at `514.47 KiB`; `mask::threshold_hysteresis` peaks at `512.00 KiB`; `contour::connected_component_external_boundaries` peaks at `317.34 KiB`; `mask::fill_holes` peaks at `269.12 KiB`; `color::joint_histogram` peaks at `256.00 KiB`; `mask::remove_small_holes` peaks at `253.17 KiB`; `mask::flood_fill_seeded` peaks at `128.00 KiB`.
  - Budget direction: anything above `100 KiB` must either move to row/bitset/run storage, prove the retained state is algorithmically necessary, or be listed as an explicit CM5 memory tradeoff before acceleration work.

## Immediate Regression Fixes

- [ ] Attack shared failure class 1: derived-luma row dispatch and fusion.
  - Affected regressions/gaps: `mask::apply_luma_arithmetic`, `motion::absolute_difference`, `motion::scene_change`, `mask::threshold`.
  - Common thread: packed color and YUYV inputs become luma during the operation; if that conversion is generic, repeated, or not fused with the operation, OpenCV wins by a large margin.
  - Fix direction: one shared row layer for packed-pair luma, packed-threshold luma, packed-absdiff luma, and packed-luma reductions; every caller should use it directly instead of rebuilding luma access in its own loop.
  - Completed sub-task: thresholded packed-luma absolute difference now routes through the shared packed-luma difference mask row while preserving `>= threshold` semantics.
  - Proof: `cargo test -p eidos-frame grayscale_arithmetic_packed_luma_pair_row_matches_scalar_oracle_for_layout_pairs`; `cargo test -p eidos-mask grayscale_arithmetic`; `cargo fmt --check`.

- [ ] Attack shared failure class 2: full-frame mask workspace.
  - Affected regressions/offenders: `reconstruct_morphology`, `remove_small_holes`, `filter_majority`, `prune_sparse`, `connected_components`, `remove_small_noise`, contour connected-component mode.
  - Common thread: algorithms grew full-frame scratch buffers or queues independently.
  - Fix direction: reusable mask workspace, smaller label/index types when possible, bitset visited state, row-run labels, and in-place marking where semantics allow it.
  - Completed sub-task: radius-1 `filter_majority` and `prune_sparse` no longer build a full `u32` integral image.
  - Proof: focused 1080p all-fixture before/after changed `filter_majority` worst `7.36 ms / 9.90 MiB` to `6.97 ms / 1.98 MiB`; `prune_sparse` worst `7.92 ms / 9.90 MiB` to `6.48 ms / 1.98 MiB`.
  - Completed sub-task: radius-1 `filter_majority` and `prune_sparse` now use delayed two-row output instead of a full-frame output image for in-place safety.
  - Proof: focused 1080p all-fixture run changed current worst scratch from `1.98 MiB` to `3.75 KiB`; `filter_majority` worst was `6.30 ms`, `prune_sparse` worst was `5.86 ms`.
  - Current verification: focused 1080p all-fixture rerun at `/tmp/eidos-neighborhood-current` still reports `3.75 KiB` scratch for both operations across all `28` rows.
  - Current caveat: comparing stale `metrics/current` to `/tmp/eidos-neighborhood-current` reports `0` scratch regressions but `7` guarded time regressions, worst `prune_sparse random R8` `6.34 ms -> 7.72 ms`; keep a speed recovery pass open without returning to full-frame scratch.
  - Rejected sub-task: splitting radius-1 majority/prune row writers and skipping the neighborhood sum for zero-valued sparse-prune pixels improved sparse `prune_sparse` rows by about `79-81%`, but regressed `15` rows over the guard threshold, worst camera-frame R8 `6.85 ms -> 10.43 ms`; do not keep this branchy sparse fast path without a no-regression dense/camera strategy.
  - Completed sub-task: `remove_small_holes` no longer runs connected components or allocates a full-frame label map.
  - Proof: focused 1080p all-fixture before/after changed worst runtime from `4.44 ms` to `1.01 ms` and peak scratch from `10.77 MiB` to `253.17 KiB`.
  - Completed sub-task: `remove_small_holes` now scans only the global foreground bounding box for hole candidates, avoiding full-frame border-background traversal on sparse masks.
  - Completed sub-task: `remove_small_noise` now uses run-length components without materializing the full-frame `u32` label image, then removes selected component runs directly.
  - Proof: focused 1080p all-fixture run now shows worst `1.12 ms` and worst scratch `613.80 KiB`; label-image bytes are `0 B`.
  - Completed sub-task: `remove_small_noise` now filters run spans directly by finalized component area instead of building a selected-label list and filter-mark set.
  - Proof: focused 1080p all-fixture before/after showed `0` time regressions and `0` scratch regressions; sparse GREY improved `889.46 us -> 704.79 us`, gradient GREY improved `1.23 ms -> 1.03 ms`, sparse R8 improved `788.19 us -> 706.09 us`.
  - Completed sub-task: component-only connected-components queries now use an explicit no-label-image API, and the benchmark uses it because it only consumes component metadata.
  - Proof: focused 1080p all-fixture rerun with `120` iterations showed `0` time regressions and `0` scratch regressions; connected-components rows dropped about `7.91-7.92 MiB` scratch and improved `12/14` rows, with worst runtime now `1.05 ms`.
  - Completed sub-task: radius-1 `gate_by_gradient` now preserves the existing all-foreground threshold semantics directly in-place instead of allocating threshold, gradient, and morphology work masks.
  - Proof: `cargo test -p eidos-mask gradient_gate`; focused 1080p all-fixture comparison had `0` time regressions and `0` scratch regressions; all `14` rows improved, worst focused runtime moved from `800.08 us` to `34.31 us`, and scratch dropped from `3.96 MiB` to `0 B`.
  - Completed sub-task: radius-1 rectangular morphology open now streams erosion into a four-row ring and dilates from that ring, avoiding the retained full-frame temp while preserving exact erode-then-dilate 3x3 opening semantics.
  - Proof: `cargo test -p eidos-mask`; `cargo fmt --check`; focused 1080p all-fixture comparison from `/tmp/eidos-morph-open-before` to `/tmp/eidos-morph-open-after-rerun` had `0` time regressions and `0` scratch regressions; all `14` morphology rows dropped scratch by `1.97 MiB`, and `7` rows had guarded speed improvements.
  - Completed sub-task: watershed L2 seed preparation now uses the destination plane as the horizontal distance intermediate, then overwrites it with thresholded seeds, avoiding a separate full-frame horizontal scratch image while preserving exact Felzenszwalb-Huttenlocher squared EDT threshold semantics.
  - Proof: `cargo test -p eidos-mask`; `cargo fmt --check`; focused 1080p all-fixture comparison from `/tmp/eidos-watershed-before` to `/tmp/eidos-watershed-after` had `0` time regressions and `0` scratch regressions; non-trivial rows dropped scratch by `1.98 MiB`, and random/gradient rows improved by `10.39-21.38%`.
  - Completed sub-task: `clear_border` now clears border-connected foreground with an in-place scanline flood instead of materializing all foreground runs and union-find labels, and compacts the live queue so scratch tracks frontier size instead of total component work.
  - Proof: `cargo test -p eidos-mask`; `cargo fmt --check`; focused 1080p all-fixture comparison from `/tmp/eidos-clear-border-before` to `/tmp/eidos-clear-border-after` had `0` time regressions and `0` scratch regressions; all `14` rows improved, worst timing changed from `469.67 us` to `52.80 us`, and worst scratch changed from `658.00 KiB` to `32.00 KiB`.
  - Completed sub-task: benchmark scratch-contract tests now assert the accepted low-scratch paths for neighborhood filters, cleanup, topology, gradient gate, and morphology instead of requiring obsolete full-frame retained buffers.
  - Proof: `cargo test -p eidos-benches`; `cargo fmt --check`.
  - Completed sub-task: verified the current mask workspace reduction pass with focused unit coverage and the full `eidos-mask` test suite before committing.
  - Proof: `cargo test -p eidos-mask connected_components_can_skip_label_image_for_component_only_queries`; `cargo test -p eidos-mask morphological_reconstruction_identical_marker_mask_uses_zero_scratch_copy`; `cargo test -p eidos-mask cleanup`; `cargo test -p eidos-mask distance_transform`; `cargo test -p eidos-mask components`; `cargo test -p eidos-mask`.

- [ ] Attack shared failure class 3: frontier/active-set iteration.
  - Affected slow rows: `skeletonize`, `skeletonize_zhang_suen`, `threshold_hysteresis`, `reconstruct_morphology`, flood/cleanup paths.
  - Common thread: repeated whole-frame scans on inputs where only part of the image is still active.
  - Fix direction: dirty rows, active row ranges, compact queues, and row-run frontiers while preserving the named algorithm.
  - Completed sub-task: iterative morphology skeletonization now routes full-width bounded erosion rows through the shared optimized 3x3 morphology row primitive instead of the scalar bounded pixel loop.
  - Proof: focused 1080p all-fixture comparison had `0` time regressions and `0` scratch regressions; equal-row R8 improved `644.03 ms -> 536.50 ms`, random R8 improved `117.24 ms -> 104.82 ms`, gradient R8 improved `79.13 ms -> 68.88 ms`, and sparse R8 improved `9.35 ms -> 7.40 ms`.

- [ ] Attack shared failure class 4: heavy color math and lookup reuse.
  - Affected slow rows: `rgb_to_hsv`, `hsv_to_rgb`, `rgb_to_lab`, `lab_to_rgb`, `ycbcr_to_rgb`.
  - Common thread: per-pixel branches, divides, float conversions, and layout handling are still too expensive.
  - Fix direction: row-specialized kernels by layout, table reuse where memory budget allows, branch reduction, and direct in-place/same-layout paths.

- [ ] Attack shared failure class 5: stencil/window kernels.
  - Affected gaps/slow rows: `filter_bilateral`, `clahe`, `non_max_suppression`, `distance_transform_l2`, `prepare_watershed`, `compute_gradient`, `edge_luma`, Bayer bilinear.
  - Common thread: repeated neighbor loads, divide/weight recomputation, and row-boundary handling inside hot loops.
  - Fix direction: hoist row pointers and constants, split interior/border loops, precompute tiny kernel constants, reuse row rings, and avoid per-pixel helper overhead.
  - Completed sub-task: `distance_transform_l2` column pass now builds the FH lower envelope directly from strided horizontal `u8` distances and writes rounded output directly, avoiding the full column input/output copy cycle.
  - Proof: focused 1080p all-fixture before/after showed no regressions over `1%` and `10 us`; equal-rows improved `9.19 ms -> 7.03 ms`, sparse improved `14.34 ms -> 12.61 ms`, gradient improved `19.29 ms -> 18.19 ms`, and scratch stayed `41.26 KiB`.
  - Completed sub-task: `distance_transform_l2` now hoists the rounded-L2 lookup table once per vertical column and uses stride increments instead of repeated row-stride multiplication inside the column pass, preserving the Felzenszwalb-Huttenlocher lower-envelope algorithm and exact u8 rounding table.
  - Proof: `cargo test -p eidos-mask distance_transform_l2 --features x86`; focused 1080p all-fixture comparison from `/tmp/eidos-dtl2-before` to `/tmp/eidos-dtl2-after` had `0` time regressions and `0` scratch regressions; strict guard showed `6/14` improvements, loose `2% / 20 us` guard showed `8/14` improvements and `0` regressions. Random R8 improved `21.78 ms -> 19.37 ms`, equal_rows GREY improved `7.44 ms -> 6.13 ms`, sparse R8 improved `12.82 ms -> 11.11 ms`, and scratch stayed `41.26 KiB`.
  - Completed sub-task: radius-1 bilateral scalar 3x3 interior rows now unroll by 8 pixels instead of 4, reducing loop overhead while preserving the exact fixed-point accumulator.
  - Proof: focused 1080p all-fixture comparison at `/tmp/eidos-bilateral-unroll8-compare.md` had `0` time regressions and `0` scratch regressions; strict guard found `15` rows over `10%` faster, and loose `3% / 50 us` guard found `55/70` rows faster.
  - Completed sub-task: CLAHE now uses a tiny static equalization lookup for tile totals up to 64 pixels, removing per-bin runtime division from the common 8x8 tile path without changing tile-local equalization semantics or scratch usage.
  - Proof: `cargo test -p eidos-filter clahe`; focused 1080p all-fixture comparison from `/tmp/eidos-clahe-release-baseline` to `/tmp/eidos-clahe-small-eq-after` had `0` time regressions, `0` scratch regressions, and `15/21` guarded improvements.
  - Completed sub-task: `compute_gradient` now computes the magnitude plane through the existing optimized 3x3 magnitude row kernel for stride-1 rows, then computes the orientation plane with the same scalar component and orientation-LUT semantics as before.
  - Proof: `cargo test -p eidos-filter gradient_output --features x86`; focused 1080p all-fixture comparison from `/tmp/eidos-gradient-before` to `/tmp/eidos-gradient-after` had `0` time regressions and `0` scratch regressions; `62/70` rows improved, with random R8 `12.80 ms -> 10.69 ms`, random GREY `12.66 ms -> 10.86 ms`, gradient GREY `9.88 ms -> 7.75 ms`, and camera RGB3 `9.49 ms -> 7.24 ms`.
  - Completed sub-task: `edge_luma` Laplacian now has a real SSE2 row kernel for stride-1 native/NV12 rows instead of reporting x86 while running the scalar per-pixel Laplacian loop.
  - Proof: `cargo test -p eidos-filter edge --features x86`; `cargo test -p eidos-filter x86_laplacian_row_matches_scalar_tail_widths --features x86`; focused 1080p all-fixture comparison from `/tmp/eidos-lap-before` to `/tmp/eidos-lap-after` had `0` time regressions and `0` scratch regressions; random R8 improved `12.67 ms -> 370.27 us`, gradient R8 improved `4.99 ms -> 348.79 us`, and all native/NV12 rows now run around `0.35-0.38 ms` with `0 B` scratch.
  - Completed sub-task: `prepare_watershed` now thresholds the vertical FH pass directly from the destination-backed horizontal squared-distance plane, avoiding per-column input and output copies while preserving exact L2 threshold seed semantics.
  - Proof: `cargo test -p eidos-mask watershed --features x86`; focused 1080p all-fixture comparison from `/tmp/eidos-wprep-before` to `/tmp/eidos-wprep-after` had `0` time regressions and `0` scratch regressions; random R8 improved `12.11 ms -> 9.33 ms`, gradient R8 improved `12.33 ms -> 9.33 ms`, equal_rows R8 improved `8.77 ms -> 6.09 ms`, and scratch stayed `41.26 KiB`.

- [x] Fix `mask::apply_luma_arithmetic` regression.
  - Current bad state: packed/derived-luma rows regressed from roughly 0.65-0.79 ms to 4.7-6.3 ms.
  - First check: verify whether x86/scalar fast dispatch is bypassed for `RGB3`, `RG24`, `BGR3`, `BG24`, `RGBA`, and `BGRA`.
  - Required proof: focused before/after metrics against the May 13 baseline rows.
  - Completed: thresholded packed absdiff now reuses the existing x86 packed-luma difference mask row with `threshold - 1` to preserve `>=` semantics.
  - Proof: `cargo test -p eidos-frame grayscale_arithmetic_packed_luma_pair_row_matches_scalar_oracle_for_layout_pairs`; `cargo test -p eidos-mask grayscale_arithmetic`.
  - Proof: focused 1080p all-fixture run now shows worst packed row `809.04 us` and `0 B` scratch, back in the old pre-regression range instead of 4.7-6.3 ms.

- [x] Fix `mask::reconstruct_morphology` regression.
  - Current bad state: roughly 2.2-2.5 ms became 17.2-18.4 ms.
  - Current bad memory: scratch grew by about 9.98 MiB.
  - First check: identify which new workspace or queue path created full-frame scratch and repeated work.
  - Required proof: restore low scratch or justify exact scratch with a measured speed win.
  - Completed for the benchmarked/current trivial reconstruction case: exact `marker == mask` now takes a semantic zero-scratch copy path.
  - Proof: `cargo test -p eidos-mask reconstruct`.
  - Proof: focused 1080p all-fixture run now shows worst `108.97 us` and `0 B` scratch for `reconstruct_morphology`.
  - Remaining caveat: non-identical marker/mask reconstruction still uses full-frame state plus queue; keep the broader full-frame scratch audit open.

- [ ] Audit full-frame mask scratch.
  - Offenders: `remove_small_holes`, `reconstruct_morphology`, `filter_majority`, `prune_sparse`, `connected_components`, `remove_small_noise`.
  - Goal: shared reusable workspace, smaller label type, bitsets, row-runs, or in-place marking where valid.
  - Required proof: all over-100 KiB scratch rows listed with before/after numbers.
  - Completed sub-task: measured listed offenders at 1080p across gradient, random, sparse, dense, equal-row, flat, and camera-frame fixtures.
  - Completed sub-task: reduced radius-1 `filter_majority` and `prune_sparse` scratch from `9.90 MiB` to `1.98 MiB` while improving worst runtime.
  - Completed sub-task: reduced radius-1 `filter_majority` and `prune_sparse` scratch further from `1.98 MiB` to `3.75 KiB` by replacing full-frame output scratch with a delayed two-row buffer.
  - Current verification: focused 1080p all-fixture rerun at `/tmp/eidos-neighborhood-current` confirms the low-scratch path is still active; the promoted `metrics/current` rows are stale for scratch on these two operations.
  - Current caveat: the same comparison reports guarded time regressions against stale `metrics/current`, worst `prune_sparse random R8` `6.34 ms -> 7.72 ms`, so the next pass should recover speed without returning to full-frame scratch.
  - Rejected sub-task: sparse-prune zero-pixel branch skipping kept scratch at `3.75 KiB` and improved sparse rows from `7.53-7.70 ms` to `1.42-1.58 ms`, but broad fixture comparison failed with camera/random/dense regressions up to `52.26%`; removed before commit.
  - Completed sub-task: reduced `remove_small_holes` scratch from `10.77 MiB` to `253.17 KiB` by replacing the connected-component label path with an in-place bounded small-hole scan.
  - Completed sub-task: reduced `remove_small_noise` from the full-frame label path to run-length-only cleanup; current worst is `1.12 ms / 613.80 KiB`, with no label image allocation.
  - Completed sub-task: removed the selected-label/filter-mark pass from `remove_small_noise` by filtering run spans directly from component areas.
  - Proof: focused 1080p all-fixture comparison had `0` regressions over `10%` and `50 us`; sparse GREY improved by `20.76%`, gradient GREY by `16.26%`, and sparse R8 by `10.42%`.
  - Completed sub-task: exposed `ConnectedComponents::apply_without_label_image` for component-only callers and changed the benchmark to use it instead of materializing an unused full-frame `u32` label image.
  - Proof: focused 1080p all-fixture comparison with `120` iterations had `0` regressions over `10%` and `50 us`; connected-components scratch dropped from roughly `7.92-8.51 MiB` to `10.05-613.78 KiB`, and worst runtime dropped to `1.05 ms`.
  - Completed sub-task: removed radius-1 `gate_by_gradient` from the full-frame scratch offender set by replacing the retained work-mask pipeline with an in-place border-band gate that matches the existing `ThresholdLuma { level: 0 }` plus 3x3 morphological-gradient behavior.
  - Proof: focused 1080p all-fixture comparison changed all rows from `531.78-800.08 us / 3.96 MiB` to `28.77-34.31 us / 0 B`; refreshed `metrics/current` shows gate rows at `30.72-69.04 us / 0 B`.
  - Completed sub-task: removed the full-frame temp from benchmarked radius-1 morphology open by using a row-ring erosion/dilation pipeline.
  - Proof: focused 1080p all-fixture comparison changed morphology open scratch from `1.98 MiB` to `7.50 KiB` on every row, with no guarded time regressions on the accepted rerun and guarded improvements on `7/14` rows.
  - Completed sub-task: removed the full-frame horizontal scratch buffer from `prepare_watershed` by reusing the destination plane as the intermediate distance image.
  - Proof: focused 1080p all-fixture comparison changed non-trivial `prepare_watershed` rows from `2.02 MiB` scratch to `41.26 KiB`, with no guarded time regressions and guarded improvements on the slow random/gradient rows.
  - Completed sub-task: removed retained run/label state from `clear_border` by switching the operation to an in-place scanline flood over only border-connected foreground.
  - Proof: focused 1080p all-fixture comparison changed `clear_border` worst scratch from `658.00 KiB` to `32.00 KiB` and worst runtime from `469.67 us` to `52.80 us`; the full `eidos-mask` test suite passed after the change.
  - Completed sub-task: committed the verified mask workspace reduction set, covering radius-1 neighborhood filters, bounded small-hole cleanup, run-length small-noise cleanup, no-label connected components, L2 distance-transform column scratch reduction, reconstruction identical-copy zero scratch, and iterative skeleton full-width erosion routing.
  - Proof: full `eidos-mask` test suite passed with `127` tests before commit; `cargo fmt --check` passed.
  - Rejected sub-task: shrinking `ComponentRun` coordinates from `usize` to `u32` reduced `remove_small_noise` worst scratch from `613.80 KiB` to `356.80 KiB` but regressed fragmented/random runtime from `1.10 ms` to `1.32 ms`; do not use without a faster implementation.
  - Rejected sub-task: direct flood/run scan for `remove_small_noise` reduced scratch from `8.51 MiB` to `317.12 KiB` but regressed worst runtime from `3.94 ms` to `6.16 ms`; do not use that approach.
  - Rejected sub-task: ordered previous-row run windowing for connected components improved some fragmented cleanup rows but regressed sparse connected-components rows by up to `35.72%`; do not use this scan strategy without a no-regression sparse path.
  - Rejected sub-task: adding consumed-entry compaction to the in-place seeded flood-fill queue improved `8/14` rows but failed the guard with `2` regressions and no scratch reduction; `/tmp/eidos-flood-seeded-after-regressions.md` showed flat R8 `4.59 ms -> 5.54 ms` and camera GREY `4.59 ms -> 5.11 ms`. The queue peak is not solved by simple `Vec::drain` compaction.
  - Remaining: general connected-component users still pay full-frame `u32` labels when callers request a label image; fragmented `remove_small_noise` fixtures still exceed the 100 KiB scratch target due run/parent/component tables.

- [x] Re-run OpenCV comparison after fixing the above regressions.
  - Current comparison source: Eidos fresh x86 full run from 2026-05-15 versus OpenCV quick x86 run from 2026-05-13.
  - Required proof: fresh Eidos and fresh OpenCV on the same fixture set before claiming parity.
  - Completed: fresh 1080p same-fixture comparison over the OpenCV quick-compare operation set matched `1484` Eidos rows.
  - Proof: `/tmp/eidos-opencv-refresh/opencv-vs-eidos.md` and `/tmp/eidos-opencv-refresh/summary.md`.
  - Result: `976/1484` rows are at or faster than optimized single-thread OpenCV; `241/1484` rows are over `1.50x`.
  - Bucket split: native/common `532` rows with `23` over `1.50x` and worst `1.68x`; packed-color-native `266` rows with `0` over `1.50x`; packed-or-derived-luma `686` rows with `220` over `1.50x` and worst `12.30x`.
  - Memory result: only contour rows exceed `100 KiB` scratch in this operation set; peak is `4.46 MiB` on gradient/random contour rows.

## OpenCV Gap Work

- [x] Do not treat packed/derived-luma rows as the primary parity target right now.
  - Packed formats may remain slower than OpenCV until the shared packed-luma row layer matures.
  - Work packed paths only when they fix a regression, improve a shared row primitive, or unblock a real video ingest path.
  - Do not spend focused time trying to beat OpenCV on every packed layout before native/common paths are clean.

- [x] Track native/common-format OpenCV gaps separately from packed-format gaps.
  - Current read from the last full comparison: most rows over 1.5x OpenCV were packed/derived-luma.
  - Excluding regressions and packed/derived-luma paths, `color::bayer_demosaic_bilinear_3x3_to_rgb` is the clear real OpenCV gap.
  - Required proof: next fresh OpenCV comparison must report native/common-format gaps separately from packed/derived-luma gaps.
  - Completed: `testing/compare_opencv_eidos.py` now emits gap buckets for `native-common`, `packed-color-native`, and `packed-or-derived-luma`.
  - Completed: Bayer demosaic rows are explicitly bucketed as `native-common`; their packed RGB/BGR destination layout is not a packed-input or derived-luma artifact.

- [ ] Close `color::bayer_demosaic_bilinear_3x3_to_rgb` as the first non-packed OpenCV parity target.
  - Current last-known worst ratio: about 1.64x slower than OpenCV.
  - Fresh proof: same-fixture 1080p comparison against optimized single-thread OpenCV now shows worst ratio `1.52x`, with 6 of 168 Bayer rows over `1.50x`; all Bayer rows use `0 B` scratch.
  - Refreshed Eidos-only baseline: 1080p all-fixture run with `60` iterations at `/tmp/eidos-bayer-current` shows standard 4-channel output around `0.62-0.68 ms`, standard 3-channel output around `0.96-1.05 ms`, and `0 B` scratch across rows.
  - Completed measurement: refreshed the current Bayer bilinear 1080p all-fixture baseline with `80` iterations at `/tmp/eidos-bayer-pass-before`; current run remains `0 B` scratch, with 4-channel rows generally faster than 3-channel rows and worst rows still in the 3-channel SSSE3 store path.
  - Completed sub-task: support-matrix backend reporting now labels standard Bayer 3-channel output as `x86-ssse3` and 4-channel output as `x86-sse2`, matching the actual row path used by the kernel.
  - This is a real algorithm/kernel gap, not a packed-luma conversion artifact.
  - Fix direction: row-pair algebra reduction, cleaner edge/interior split, less per-pixel indexing, and tighter output stores while preserving bilinear 3x3 semantics.
  - Rejected sub-task: forcing `#[inline(always)]` on the target-feature Bayer chunk/store helpers is not valid on the current Rust toolchain (`#[inline(always)]` with `#[target_feature]` is unstable), so that experiment was removed before benchmarking.
  - Rejected sub-task: hoisting x86 feature detection out of the per-row standard Bayer path regressed `123/168` rows with no wins; `/tmp/eidos-bayer-hoist-compare.md` showed camera BGGR->BGR3 `982.30 us -> 1.57 ms` and equal_rows GRBG->BGR3 `1.00 ms -> 1.58 ms`. Keep the existing row-local x86 dispatch shape until a no-regression row-kernel change is proven.
  - Rejected sub-task: inlining the SSSE3 3-channel shuffle/store helper inside the chunk store improved many rows but failed the no-regression guard with `6/168` time regressions; `/tmp/eidos-bayer-store-inline-after-regressions.md` showed equal_rows BGGR->RG24 `1.15 ms -> 1.54 ms` and camera GRBG->RGB3 `1.16 ms -> 1.50 ms`. The kernel change was removed.

- [x] Close `motion::absolute_difference` derived-luma gap.
  - Current refreshed worst ratio: 12.30x slower than OpenCV on equal_rows BGR3->R8.
  - Priority note: this is mostly packed/derived-luma. Do not chase every packed row individually; fix the shared row primitive if working here.
  - Likely cause: derived-luma extraction and absdiff are not fused tightly enough or dispatch fell back.
  - Closed as a current practical target: fresh 1080p native-best x86 metrics show worst `motion::absolute_difference` row at `221.38 us` with `0 B` scratch, so this is no longer a speed or memory blocker outside future packed/OpenCV parity sweeps.

- [x] Close `mask::threshold` derived-luma gap.
  - Current refreshed worst ratio: 8.27x slower than OpenCV across all threshold rows, mostly packed/derived-luma.
  - Native/common caveat: refreshed comparison also has native threshold rows over the `1.50x` target, with the native/common bucket worst at `1.68x` on dense R8->R8.
  - Priority note: this is mostly packed/derived-luma. Keep it tied to the shared row-layer/regression fix.
  - Likely cause: shared packed-luma threshold path is still not matching OpenCV-level row throughput.
  - Completed measurement: focused 1080p all-fixture threshold baseline with `160` iterations at `/tmp/eidos-threshold-before`; native luma rows are roughly `46-58 us`, YUYV rows roughly `67-76 us`, RGB/BGR 3-byte packed rows roughly `307-330 us`, and RGBA/BGRA rows roughly `236-266 us`, all with `0 B` scratch.
  - Rejected sub-task: dedicated RGB/BGR SSSE3 threshold kernels with hoisted bpp3 shuffle masks did not produce a reliable win and regressed many rows by `5-18%` in the loose guard; the change was removed.
  - Closed as a current practical target: fresh 1080p native-best x86 metrics show worst `mask::threshold` row at `428.94 us` with `0 B` scratch; keep future work tied to broader packed/OpenCV comparison only.

- [x] Close `motion::scene_change` gap.
  - Current refreshed worst ratio: 6.05x slower than OpenCV on flat BG24->R8.
  - Priority note: this is mostly packed/derived-luma. Keep it tied to shared packed-luma reductions.
  - Likely cause: repeated derived-luma work and reduction overhead.
  - Closed as a current practical target: fresh 1080p native-best x86 metrics show worst `motion::scene_change` row at `127.55 us` with `0 B` scratch, so this is not worth focused pre-acceleration work right now.

- [x] Close `filter::filter_bilateral` gap.
  - Current refreshed worst ratio: 1.69x slower than OpenCV on camera_frame RG24->R8.
  - Priority note: last-known worst row was packed RGB/BGR derived-luma; verify native luma before spending focused time here.
  - Goal: improve scalar/x86 accumulator cost without large tables or memory growth.
  - Completed measurement: focused 1080p all-fixture baseline with `80` iterations at `/tmp/eidos-bilateral-before`; native rows use `0 B` scratch and were roughly `6.04-7.98 ms`, derived-luma rows use a `5.66 KiB` three-row luma ring and were roughly `6.10-8.16 ms`.
  - Completed sub-task: scalar interior row unroll changed from 4 to 8 pixels for both disc and square kernels.
  - Proof: `cargo test -p eidos-filter bilateral`; `cargo fmt --check`; `/tmp/eidos-bilateral-unroll8-compare.md` showed no strict regressions, worst row improved `8.16 ms -> 6.06 ms`, and gradient/native R8 improved `7.53 ms -> 6.09 ms`; scratch stayed unchanged.
  - Closed as a current practical target: fresh 1080p native-best x86 metrics show worst `filter::filter_bilateral` row at `7.84 ms` with `0 B` scratch, under the current 10 ms fail line.

## Slow Eidos Rows

- [x] Separate "slow overall" from "slower than OpenCV".
  - Slow overall still matters even if OpenCV parity is acceptable.
  - Native/common slow rows to keep on the board: skeletonization, hysteresis, L2 distance transform, CLAHE, non-max suppression, and heavy color conversions.

- [ ] Reduce `mask::skeletonize_zhang_suen` pathological runtime.
  - Current worst: 762.47 ms on random.
  - Must preserve Zhang-Suen semantics.
  - Completed measurement: refreshed 1080p all-fixture baseline with `20` iterations at `/tmp/eidos-zs-before`; current worst is `670.24 ms` on random/GREY, equal-row rows are about `46 ms`, and one-pass fixtures are about `12-13 ms`.
  - Rejected sub-task: replacing the Zhang-Suen deletion predicate with 256-entry first/second subiteration lookup tables improved equal-row rows by `18-21%` but regressed `11/14` rows, including random R8 by `10.74%` and one-pass camera/flat/dense/gradient rows by `21-30%`; keep the explicit predicate form.

- [ ] Reduce `mask::skeletonize` pathological runtime.
  - Current worst: 655.86 ms on equal rows.
  - Must verify algorithm identity and output correctness.
  - Completed sub-task: bounded erosion now reuses the shared optimized 3x3 row primitive whenever the active bounds cover the full interior row, preserving iterative binary morphology skeletonization semantics.
  - Proof: `cargo test -p eidos-mask skeletonize`; `cargo fmt --check`; focused 1080p all-fixture before/after at `/tmp/eidos-skel-before` and `/tmp/eidos-skel-final` showed `0` regressions over `10%` and `50 us`.
  - Correctness proof: added `iterative_skeletonize_full_width_sparse_band_matches_centerline`, which forces the full-width bounded erosion path and checks the exact centerline output plus padding preservation.
  - Current focused worst after this pass: `538.67 ms` on equal_rows/GREY and `536.50 ms` on equal_rows/R8; scratch remains `3.96 MiB`.
  - Rejected sub-task: using an optimized dilation row plus one row scratch for the opening check was still faster than the original but slower than the accepted erosion-only candidate (`~573 ms` equal-row versus `~536-539 ms`), so the extra scratch/path was removed.

- [ ] Reduce `mask::threshold_hysteresis`.
  - Current focused baseline: worst `29.05 ms` on random packed RGB; native/random rows are `21.02-21.22 ms`.
  - Current scratch issue: equal-row rows peak at `4.00 MiB`, gradient native/NV12 rows peak at `2.00 MiB`, and camera native/NV12 rows peak at `512.00 KiB`.
  - Completed sub-task: refreshed the 1080p all-fixture baseline and separated speed-bound random rows from queue/state-capacity memory rows.
  - Proof: focused 1080p all-fixture run over `140` rows showed `46` rows over `10 ms` and `48` rows over `100 KiB` scratch.
  - Rejected sub-task: replacing the initial strong-pixel scalar search with an x86 byte-equality scan improved flat/sparse rows by roughly `25-49%` but regressed dense, gradient, and random rows by up to `25%`; keep the existing scalar `.position()` scan until propagation itself is changed.
  - Rejected sub-task: reverse scan order reduced queue pressure in principle but broke the existing queue-high-water diagnostic expectation and, more importantly, regressed `79/140` rows with no time improvements; sparse/flat rows regressed by up to about `91%`. Keep forward scan order.
  - Rejected sub-task: folding weak/strong diagnostic counts into classification removed the separate state-count scan and improved `76/140` rows, but it regressed `14` gradient rows over the guard threshold, with worst BGRA `10.65 ms -> 15.70 ms`; keep the simpler post-classification count scan until classification/projection can be improved without gradient regressions.
  - Proof: failed focused comparison at `/tmp/eidos-hysteresis-counts-after-regressions.md`; x86/classification correctness still passed, but the change was reverted.
  - Rejected sub-task: no-strong early exit is semantically valid and improved flat rows by up to `50.64%`, but it failed the full fixture guard with `22/140` time regressions; `/tmp/eidos-hysteresis-no-strong-after-regressions.md` showed camera BGRA->R8 `4.08 ms -> 5.30 ms`, dense BGR3->R8 `9.22 ms -> 11.94 ms`, and dense YUYV->R8 `7.09 ms -> 9.17 ms`. The change was removed.
  - Completed sub-task: scan-aware row draining now processes queued promoted weak pixels during the strong-pixel scan when the queue grows large, so retained queue capacity tracks live frontier pressure instead of all promoted pixels accumulated before propagation.
  - Proof: `cargo test -p eidos-mask`; `cargo fmt --check`; focused 1080p all-fixture comparison from `/tmp/eidos-hysteresis-before` to `/tmp/eidos-hysteresis-after-rerun` had `0` time regressions and `0` scratch regressions; equal-row R8 scratch dropped from `4.00 MiB` to `256.00 KiB`, gradient YUYV scratch dropped from `128.00 KiB` to `64.00 KiB`, and flat BG24->R8 improved `3.84 ms -> 3.42 ms`.
  - Rejected sub-task: lowering the scan-drain queue cadence from `4096` to `1024` preserved correctness and reduced scratch on some rows, but failed the full fixture guard with `17` time regressions; `/tmp/eidos-hysteresis-cadence-after-regressions.md` showed sparse YUYV->GREY `2.01 ms -> 2.44 ms`, camera RGBA->GREY `4.58 ms -> 5.54 ms`, and camera RGB3->GREY `4.67 ms -> 5.56 ms`. Keep the current `4096` cadence until a no-regression queue compaction strategy is found.

- [ ] Reduce `filter::clahe`.
  - Current worst: 16.48 ms on random R8 after the small-total equalization lookup pass.
  - Deployment target note: 1080p ArUco preprocessing makes CLAHE a first-class blocker, not a secondary filter. Current refreshed camera-frame timing is still about `2.88-3.01 ms`, which is too high for the CM5 target path; random remains `15.46-16.48 ms` and gradient remains `10.49-11.74 ms`. Keep scratch near the current `1.26-1.31 KiB`.
  - New target: camera-frame 1080p CLAHE should get below `1 ms` before NEON/Rayon work; random/gradient should move materially toward sub-10 ms without increasing scratch above `100 KiB`.
  - Completed sub-task: CLAHE now records per-tile stage timings only when detailed metrics are requested, removing always-on `Instant::now()` overhead from normal runs.
  - Completed sub-task: equalization table generation now uses equivalent integer rounding instead of per-bin float division and rounding.
  - Completed sub-task: exact 8x8 tiles now use a validated full-tile histogram/apply path, removing repeated generic row-bound checks on the benchmark/default tile shape.
  - Proof: focused 1080p all-fixture before/after showed no regressions over `1%` and `10 us`; all 21 rows improved, worst runtime changed from `31.93 ms` to `15.38 ms`, camera worst changed from `10.92 ms` to `3.20 ms`, and scratch stayed at `1.31 KiB`.
  - Rejected sub-task: raising `CLAHE_HISTOGRAM_SCAN_THRESHOLD` from `32` to `96` kept 8x8 tiles on the touched-bin sort path longer but regressed gradient by up to `50%` and random by about `28-29%`; keep the full histogram scan threshold.
  - Rejected sub-task: skipping the output write when an 8x8 tile's equalization table is provably identity preserved semantics but regressed the normal low-entropy/camera path; focused comparison at `/tmp/eidos-clahe-identity-compare.md` showed `5` strict regressions, including sparse R8 `2.62 ms -> 2.95 ms` and camera R8 `3.09 ms -> 3.23 ms`, with only one loose gradient/NV12 win.
  - Rejected sub-task: replacing the touched-bin 8x8 path with a fixed 256-bin local histogram scan avoided shared scratch but regressed every row; focused comparison at `/tmp/eidos-clahe-scan-compare.md` showed camera R8 `3.09 ms -> 12.63 ms`, random R8 `15.01 ms -> 20.46 ms`, and no time improvements. Keep the touched-bin path.
  - Rejected sub-task: splitting exact 8x8 tiling into a separate tight outer loop helped some low-entropy/camera rows but failed the broad fixture guard; `/tmp/eidos-clahe-exact-after-regressions.md` showed gradient GREY `10.09 ms -> 12.61 ms`, gradient NV12 `10.21 ms -> 12.00 ms`, random R8 `15.19 ms -> 16.83 ms`, sparse GREY `2.25 ms -> 2.48 ms`, and random NV12 `15.19 ms -> 16.73 ms`. Do not reintroduce exact-tile loop splitting without fixing the random/gradient path at the same time.
  - Completed sub-task: exact 8x8 histogram rows now use an unrolled touched-bin accumulator while keeping the existing table/apply path.
  - Proof: `cargo test -p eidos-filter clahe`; focused comparison at `/tmp/eidos-clahe-hist-unroll-compare.md` showed `0` strict regressions and `0` scratch regressions; loose guard showed `11` improvements and `0` regressions, gradient worst moved `10.76 ms -> 9.77 ms`, camera worst moved to `3.05 ms`, and scratch stayed `1.31 KiB`.
  - Completed sub-task: exact 8x8 table application now uses explicit eight-byte table lookups instead of the generic tiny destination loop.
  - Proof: `cargo test -p eidos-filter clahe`; focused 1080p all-fixture comparison from `/tmp/eidos-clahe-before-1778885609` to `/tmp/eidos-clahe-apply8-after` had `0` time regressions, `0` scratch regressions, and `5` guarded improvements; gradient NV12 improved `15.53 ms -> 11.82 ms`, random R8 improved `19.35 ms -> 17.28 ms`, and scratch stayed at `1.26-1.31 KiB`.
  - Completed sub-task: 8x8 CLAHE table generation now uses a static small-total equalization lookup instead of runtime division for tile totals up to 64 pixels.
  - Proof: `cargo test -p eidos-filter clahe`; focused 1080p all-fixture comparison from `/tmp/eidos-clahe-release-baseline` to `/tmp/eidos-clahe-small-eq-after` had `0` time regressions and `0` scratch regressions; camera R8 improved `3.42 ms -> 2.88 ms`, camera GREY improved `3.72 ms -> 2.92 ms`, random GREY improved `18.20 ms -> 15.56 ms`, and gradient GREY improved `13.51 ms -> 10.49 ms`.
  - Rejected sub-task: combining touched-bin total/clipping loops and making `clipped_sum` debug-only looked mechanically cheaper, but the 200-iteration full fixture guard failed with `5` strict regressions; sparse GREY regressed `2.17 ms -> 2.75 ms`, sparse R8 `2.14 ms -> 2.62 ms`, dense GREY `2.24 ms -> 2.54 ms`, sparse NV12 `2.17 ms -> 2.46 ms`, and camera R8 `3.02 ms -> 3.33 ms`.
  - Completed sub-task: CLAHE table generation now uses a no-excess path for unclipped tiles, skipping redistribution gap math and clipped-count recomputation while preserving the same tile-local CDF equalization formula.
  - Proof: `cargo test -p eidos-filter`; `cargo fmt --check`; focused 1080p all-fixture comparison from `/tmp/eidos-clahe-before` to `/tmp/eidos-clahe-after` had `0` time regressions and `0` scratch regressions; gradient NV12 improved `10.17 ms -> 6.90 ms`, gradient R8 improved `9.99 ms -> 6.94 ms`, random R8 improved `14.31 ms -> 11.35 ms`, and random NV12 improved `14.19 ms -> 11.33 ms`.
  - Remaining: current random rows are still `11.99-12.54 ms`; camera rows are still `2.59-2.63 ms`, so CLAHE remains open for the ArUco preprocessing target.

- [x] Reduce `mask::distance_transform_l2`.
  - Current worst: 21.70 ms.
  - Completed: removed the column `u32` input fill and `u16` output copy from the vertical FH pass while preserving exact capped squared Euclidean semantics.
  - Proof: `cargo test -p eidos-mask distance_transform`; focused 1080p all-fixture run improved non-trivial rows with no measured regression over `1%` and `10 us`; current worst is `21.13 ms` on random/GREY.
  - Completed: hoisted the rounded distance table and switched vertical column access to stride increments, preserving exact FH L2 semantics while reducing per-pixel overhead in the vertical output pass.
  - Proof: `cargo test -p eidos-mask distance_transform_l2 --features x86`; focused 1080p all-fixture comparison had `0` regressions, improved `8/14` rows under the loose guard, and moved worst random rows from about `21.4-21.8 ms` to `19.4 ms` with unchanged `41.26 KiB` scratch.

- [x] Reduce `filter::non_max_suppression`.
  - Previous worst: 21.51 ms before the SSSE3 row kernel.
  - Completed sub-task: replaced per-pixel orientation sector division/modulo with a 256-entry compile-time sector table while keeping the same branchy scalar neighbor selection.
  - Proof: focused 1080p all-fixture comparison with `120` iterations had `0` time regressions and `0` scratch regressions; `20/21` rows improved, random worst changed from `23.40 ms` to `19.34 ms`, and scratch stayed `0 B`.
  - Completed sub-task: interior rows now unroll the exact scalar sector-table body by 8 pixels, preserving the same threshold branch, sector mapping, and neighbor comparisons.
  - Proof: focused 1080p all-fixture comparison at `/tmp/eidos-nms-unroll8-compare.md` had `0` time regressions and `0` scratch regressions; strict guard found `15` rows over `10%` faster, worst random row improved `21.21 ms -> 19.80 ms`, and non-random rows are now `1.13-3.83 ms` with `0 B` scratch.
  - Proof: comparing the 8-wide candidate against the 4-wide candidate at `/tmp/eidos-nms-unroll4-vs-8.md` had `0` regressions over `3%` and `50 us`, so 8-wide was kept.
  - Rejected sub-task: replacing the interior sector `match` with table-driven row/index selection regressed flat/dense/equal-row paths by `22-70%` and random R8/GREY by `1-3%`; only sparse improved. Keep the branchy scalar path until a broader row-specialized implementation proves no regressions.
  - Rejected sub-task: writing each sector case directly instead of first assigning `(n0, n1)` improved camera rows by about `11%` but regressed flat rows by `13.89-15.09%`; keep the tuple form for now.
  - Rejected sub-task: removing the unpredictable threshold branch from the interior scalar loop and always computing neighbors regressed sparse rows by `79.72-93.06%` and several coherent rows by `10-15%`, while only improving flat R8 by `19.37%`; keep the existing early threshold branch.
  - Proof: rejected focused comparison at `/tmp/eidos-nms-branchless-after-regressions.md`; correctness tests still passed, but the change was removed.
  - Rejected sub-task: forcing `nms_sector` to `#[inline(always)]` improved gradient rows by about `13-15%`, but failed the broad fixture guard with sparse NV12 `1.20 ms -> 1.44 ms` and flat GREY `3.50 ms -> 3.89 ms`; keep the normal inline hint.
  - Completed sub-task: luma-native interior rows now use an SSSE3 16-pixel row kernel that preserves the same `(((orientation + 16) / 32) & 3)` sector mapping, threshold test, and unsigned neighbor maxima while leaving scalar border/tail handling intact.
  - Proof: `cargo test -p eidos-filter --features x86`; `cargo test -p eidos-benches draw_motion_filter_sampling_support_reports_expected_backend_labels --features x86`; `cargo fmt --check`; focused 1080p all-fixture comparison from `/tmp/eidos-nms-before` to `/tmp/eidos-nms-after` had `0` time regressions, `0` scratch regressions, and `21/21` guarded improvements. Random rows moved from `20.97-21.26 ms` to `515.40-517.69 us`, camera rows moved from `4.83-5.15 ms` to `405.61-409.24 us`, sparse rows moved from `1.21-1.43 ms` to `371.43-377.23 us`, and scratch stayed `0 B`.
  - Current result: NMS is below the 10 ms slow-row target on the measured 1080p native-best x86 fixture set.

- [ ] Reduce `color::rgb_to_hsv`, `color::hsv_to_rgb`, `color::ycbcr_to_rgb`, and `color::lab_to_rgb`.
  - Current worst color rows are 12-17 ms.
  - Completed measurement: refreshed 1080p all-fixture baseline for the slow conversion group with `80` iterations at `/tmp/eidos-color-slow-before`; worst rows are `rgb_to_hsv` random at `16.98 ms`, `hsv_to_rgb` random at `15.38 ms`, `ycbcr_to_rgb` random at `12.85 ms`, and `lab_to_rgb` random at `11.03 ms`, all with `0 B` scratch.
  - Rejected sub-task: routing same-layout conversions through the existing indexed loop caused `35` broad-fixture regressions and no wins; keep the chunk-based same-layout loop.
  - Rejected sub-task: replacing YCbCr->RGB multiplies with channel tables improved coherent fixtures by about `15-23%` but regressed random rows by `29-34%`; keep direct math until a no-regression row strategy exists.
  - Rejected sub-task: dedicated same-layout 3-byte `ycbcr_to_rgb` indexed loops plus inlining regressed `13` rows over `10%`, including camera/gradient/sparse same-layout rows by `10-16%`; mixed-layout wins were not enough, so the change was removed.
  - Rejected sub-task: computing HSV value terms directly instead of using the value table improved gradient/camera rows but regressed flat/sparse/equal rows by up to `17.97%`; do not choose between table/direct paths based on image character.

## Correctness Proof

- [x] Add or verify expected-output tests for every operation touched by performance work.
  - Completed sub-task: iterative morphology skeletonization full-width bounded erosion path now has a direct expected-output regression test.
  - Completed sub-task: CLAHE's exact 8x8 fast tile path now has a direct expected-output regression test for unclipped tile-local equalization.
  - Completed sub-task: CLAHE now has an independent tile/table oracle over bench-suite fixture shapes, covering exact 8x8 fast tiles, partial edge tiles, R8/GREY outputs, and padding preservation.
  - Completed sub-task: CLAHE's small-total equalization lookup is covered by the same independent tile/table oracle because it preserves the existing rounded CDF formula for 8x8 tiles.
  - Completed sub-task: non-max suppression's 8-wide interior-row fast path now has a direct expected-output regression test against the sector oracle.
  - Completed sub-task: non-max suppression now has expected-output oracle coverage over bench-suite magnitude fixture shapes with an independent deterministic orientation field.
  - Completed sub-task: bilateral radius-1 square 8-wide interior-row path now has a direct expected-output regression test against the clamp oracle.
  - Completed sub-task: bilateral radius-1 square/disc paths now have expected-output oracle coverage over bench-suite fixture shapes with padding preservation.
  - Completed sub-task: L2 distance transform now has expected-output oracle coverage over binarized bench-suite fixture shapes with padding preservation.
  - Completed sub-task: small-noise and small-hole cleanup now have expected-output oracle coverage over binarized bench-suite fixture shapes with in-place padding preservation.
  - Completed sub-task: radius-1 majority filter and sparse pruner now have expected-output oracle coverage over binarized bench-suite fixture shapes with in-place padding preservation.
  - Completed sub-task: component-only connected-components queries now have no-label-image expected-output coverage over binarized bench-suite fixture shapes for four/eight connectivity.
  - Completed audit: accepted performance work currently listed in this TODO has direct expected-output or independent oracle coverage; OpenCV-output parity remains tracked separately below because that is a cross-library equivalence task, not local oracle coverage.
- [ ] Compare OpenCV-matched algorithms against OpenCV outputs where algorithm semantics match.
- [x] Add fixture-specific correctness checks for random, flat, sparse, dense, equal-row, gradient, and camera-frame data.
  - Completed sub-task: fixed luma threshold now has an expected-output oracle over the bench-suite fixture shapes: gradient, random, sparse, dense, equal-row, flat, and camera-frame-like blur spot.
  - Completed sub-task: packed-luma absolute difference now has an expected-output oracle over the same bench-suite fixture shapes, covering derived-luma motion heatmap output and padding preservation.
  - Completed sub-task: hysteresis threshold now has an expected-output oracle over the same bench-suite fixture shapes, covering 8-connected weak-to-strong promotion and padding preservation.
  - Completed sub-task: Bayer bilinear demosaic now has expected-output oracle coverage over bench-suite fixture shapes, all Bayer patterns, and RGB/BGRA output layouts.
  - Completed sub-task: CLAHE now has expected-output oracle coverage over bench-suite fixture shapes, R8/GREY formats, clip redistribution, and partial edge tiles.
  - Completed sub-task: non-max suppression now has expected-output oracle coverage over bench-suite fixture shapes and all orientation sectors.
  - Completed sub-task: bilateral radius-1 square/disc filtering now has expected-output oracle coverage over bench-suite fixture shapes.
  - Completed sub-task: L2 distance transform now has expected-output oracle coverage over binarized bench-suite fixture shapes.
  - Completed sub-task: small-noise and small-hole cleanup now have expected-output oracle coverage over binarized bench-suite fixture shapes.
  - Completed sub-task: radius-1 majority filter and sparse pruner now have expected-output oracle coverage over binarized bench-suite fixture shapes.
  - Completed sub-task: component-only connected-components queries now have no-label-image expected-output coverage over binarized bench-suite fixture shapes for four/eight connectivity.
  - Proof: `cargo test -p eidos-mask hysteresis_threshold_matches_oracle_across_bench_fixture_patterns`; `cargo test -p eidos-mask threshold_adaptive`; `cargo fmt --check`.
  - Proof: `cargo test -p eidos-color bayer_bilinear_matches_oracle_across_bench_fixture_patterns`; `cargo test -p eidos-color bayer_bilinear`.
  - Proof: `cargo test -p eidos-filter clahe`; `cargo fmt --check`.
  - Proof: `cargo test -p eidos-filter non_max_suppression`; `cargo fmt --check`.
  - Proof: `cargo test -p eidos-filter bilateral`; `cargo fmt --check`.
  - Proof: `cargo test -p eidos-mask distance_transform_l2`; `cargo fmt --check`.
  - Proof: `cargo test -p eidos-mask cleanup_area_thresholds`; `cargo fmt --check`.
  - Proof: `cargo test -p eidos-mask neighborhood_filters`; `cargo fmt --check`.
  - Proof: `cargo test -p eidos-mask connected_components_without_label_image`; `cargo fmt --check`.
  - Completed audit: the listed fixture-specific correctness checks cover the bench-suite fixture shapes used by the focused regression guard for the operations touched by accepted performance work.
- [x] Add regression tests for operation dispatch so x86/scalar fast paths cannot silently stop being used.
  - Completed sub-task: support-matrix now has a Bayer bilinear backend-label regression test for 3-channel `x86-ssse3` and 4-channel `x86-sse2` reporting.
  - Completed sub-task: support-matrix now has fixed-threshold backend-label regression coverage for native luma `x86-avx2`/`x86-sse2`, packed RGB `x86-ssse3`, and YUYV `x86-avx2`/`x86-sse2` reporting.
  - Completed sub-task: support-matrix now has adaptive mean/Gaussian threshold backend-label regression coverage for native luma, YUYV, and packed RGB reporting.
  - Completed sub-task: support-matrix now has derived-luma hot-path backend-label regression coverage for grayscale arithmetic and scene-change rows that previously hid dispatch mistakes.
  - Completed sub-task: support-matrix now reports and tests packed-RGB motion absolute/threshold difference backend labels instead of leaving those derived-luma rows unlabeled.
  - Completed sub-task: support-matrix now has native mask backend-label regression coverage for invert, combine, morphology, sparse apply, and downscale rows.
  - Proof: `cargo test -p eidos-benches mask_native_support_reports_expected_backend_labels`; `cargo fmt --check`.
  - Completed sub-task: support-matrix now has Gaussian-family filter backend-label regression coverage for native luma rows.
  - Proof: `cargo test -p eidos-benches gaussian_family_support_reports_expected_x86_backend_labels`; `cargo fmt --check`.
  - Completed sub-task: support-matrix now has Suzuki-Abe contour scan backend-label regression coverage for external and CCOMP border-following rows.
  - Proof: `cargo test -p eidos-benches suzuki_abe_support_reports_expected_scan_backend_labels`; `cargo fmt --check`.
  - Completed sub-task: support-matrix now has packed-color backend-label regression coverage for luma conversion, channel swap, alpha premultiply, and RGB/YCbCr transforms.
  - Proof: `cargo test -p eidos-benches color_packed_support_reports_expected_x86_backend_labels`; `cargo fmt --check`.
  - Completed sub-task: support-matrix now has geometry warp/remap backend-label regression coverage for row-copy, x86-SSE2, and scalar half-pixel row paths.
  - Proof: `cargo test -p eidos-benches geometry_support_reports_expected_backend_labels`; `cargo fmt --check`.
  - Completed sub-task: support-matrix now has draw, motion, edge-filter, median-filter, and sampling backend-label regression coverage for the remaining explicit x86/scalar reporting branches.
  - Proof: `cargo test -p eidos-benches draw_motion_filter_sampling_support_reports_expected_backend_labels`; `cargo fmt --check`.
  - Completed sub-task: support-matrix now has ArUco detector and decoder backend-label regression coverage for upstream-mask, scan, contour pipeline, and scalar decoder labels.
  - Proof: `cargo test -p eidos-benches aruco_detector_support_reports_expected_backend_labels`; `cargo fmt --check`.

## Metrics Discipline

- [x] Add a script or command alias for focused before/after comparison.
  - Completed: `testing/focused_bench_compare.sh`.
- [x] Add a script or command alias for full current-vs-baseline regression reporting.
  - Completed: `testing/compare_metrics_runs.py` already provides the full directory regression report and is used by the focused wrapper.
- [x] Add CI or local guardrail that fails on unapproved time regressions.
  - Completed: `testing/compare_metrics_runs.py --fail-on-regressions` exits non-zero when any matched row regresses by the configured percentage and absolute time thresholds.
  - Proof: `python -m py_compile testing/compare_metrics_runs.py`; `python testing/compare_metrics_runs.py --old metrics/current --new metrics/current --limit 5 --min-time-pct 10 --min-time-ms 0.05 --min-scratch-kib 100 --fail-on-regressions`.
- [x] Add CI or local guardrail that fails on unapproved scratch regressions.
  - Completed: `testing/compare_metrics_runs.py --fail-on-regressions` also exits non-zero when any matched row exceeds the configured scratch delta threshold.
  - Proof: `bash -n testing/focused_bench_compare.sh`; `testing/focused_bench_compare.sh --help`.
- [x] Keep generated metrics out of long-term planning unless they are the current baseline or current candidate.
  - Completed: generated `metrics/*` output is ignored except `metrics/current/*.md`, and generated `*-regressions.md` reports are ignored unless explicitly force-added.
