# TODO

## Current Focus

Drive the reusable ArUco/AprilTag primitive path toward a CM5 average near
1 ms/frame. The hard 3 ms/frame ceiling is an intermediate tail-control gate,
not the end goal. The current three-pass shape cannot be the main plan anymore:
full-frame mask materialization plus full-frame CCL plus ROI mask/contour
rescans is already too expensive before decode. New work should prioritize
radical reusable primitive shapes that remove whole passes or materialized
intermediates, while still avoiding detector-only shortcuts, data caps,
frame-specific skips, hidden algorithm changes, direct rayon use, or pipeline
fusion.

Current measured CM5 path on `recording_7d7ca24f`, 200 predecoded
`1280x800` gray frames, scalar stage scheduling with NEON-enabled kernels:

| Stage | CM5 Avg | Local x86 Avg | Current concern |
| --- | ---: | ---: | --- |
| box-local high-pass mask | 1.01 ms | 270.65 us | Full-frame threshold and full mask write |
| run-length CCL no-label | 1.15 ms | 436.90 us | Main remaining full-frame scan and tail variance |
| ROI Suzuki quad candidates | 544.90 us | ~210-300 us | Secondary hot stage; rescans survivor ROIs |
| ROI decode | 10.97 us | ~4 us | Not currently a bottleneck |
| estimated total | 2.69 ms | 931.77 us | Still about 2.7x above the 1 ms CM5 average goal |

Structural conclusion: another 5-10% from CCL or ROI is useful but not enough.
The needed average reduction is roughly 1.69 ms/frame on CM5. That requires
removing major work, not only shaving the existing work.

Strict CM5 per-frame totals:

| Metric | Value |
| --- | ---: |
| average total | 2.69 ms |
| max total | 3.68 ms |
| frames over 3 ms | 29 / 200 |
| frames over 2.5 ms | 147 / 200 |
| worst total frame | from latest guarded report |
| worst CCL frame | 7905 components, CCL max 1.66 ms |
| worst mask frame | mask max 1.48 ms |
| worst ROI frame | ROI max 1.45 ms |

Current CCL scratch:

| Target | Scratch |
| --- | ---: |
| strict run-length CCL retained scratch | ~204 KiB avg |
| strict run-length CCL retained scratch max | ~231 KiB |

Rules:

- Do not add or directly use rayon for this pass. It is fine to make data
  structures and stage APIs easier to split later.
- Do not discard detections or cap ROIs as a speed trick.
- Do not fuse the detector pipeline yet.
- Do not add detector-private CV operations; reusable primitives belong in the
  appropriate CV crate.
- Every completed task must produce a report under `metrics/current/`.
- Every algorithmic change must name the algorithm or mode explicitly.
- Use per-frame CSV totals and sorted worst-frame analysis after every change;
  stage averages alone are not enough for the 3 ms ceiling.
- Treat the 1 ms CM5 average goal as the real optimization target. A change
  that only reduces the max but leaves the average flat is useful tail work,
  not completion.

## End Goal: 1 ms CM5 Average

- [ ] Stop treating the current mask -> CCL -> ROI Suzuki rescan path as the
      primary route to 1 ms. Keep it as the correctness/control baseline, but
      prioritize alternative primitive graphs that avoid at least one of:
      full-frame binary writes, full-frame component materialization, or
      per-ROI mask rescans.
- [ ] Build a production-comparable 1 ms average gap report that shows the
      exact per-stage reduction needed from the current guarded CM5 baseline:
      mask, CCL, ROI, decode, and total. This report should make clear whether
      the next 1.69 ms must come from better algorithms, less full-frame work,
      lower write volume, lower ROI rescan area, or lower constant overhead.
- [ ] Add a cumulative savings simulator for the 1 ms average target, not just
      the 3 ms ceiling. Given hypothetical per-stage savings in microseconds,
      report new average, P95, max, and frames over 3 ms without changing the
      detector work.
- [ ] Research and prototype at least one more radical non-fused reusable
      primitive path that could remove full-frame work from the average path:
      examples include run-list-native quad candidate generation, candidate
      stats directly from threshold rows, or contour-from-runs without ROI mask
      materialization. It must preserve valid candidates and remain usable as a
      generic primitive, not a detector-private shortcut.

## Radical Primitive Candidates

- [ ] Prototype a streaming threshold-to-runs primitive:
      `gray frame -> row-local threshold state -> foreground runs`, with no
      full-frame binary mask write. The output must be a reusable run-list
      image primitive that downstream CCL, morphology, contour, and detector
      stages can consume. Compare it against the current mask bytes for counts
      and against current timing for average/P95/max.
- [ ] Prototype run-list CCL fed directly from streaming threshold rows. This
      should merge threshold and CCL data movement without making a
      detector-private fused node: the boundary between primitives is the
      run-list stream, not a materialized mask image. Prove accepted component
      stats match the current prefilter.
- [ ] Prototype run-list-native quad candidate extraction. Avoid creating ROI
      masks and avoid Suzuki rescans where the component/run geometry already
      contains enough boundary information. Candidate extraction can use run
      endpoints, component bbox, convex hull from boundary runs, line fitting,
      or corner scoring, but must not cap candidates or drop valid components
      as a speed trick.
- [ ] Prototype contour-from-runs as a reusable contour backend. Input is a
      binary run-list image or component run spans; output is standard contour
      data. This is the generic replacement path for ROI Suzuki when a full
      mask exists only because the current contour API demands one.
- [ ] Prototype tile-level threshold statistics as a reusable image-stat
      primitive. The goal is not downscaling or skipping valid data; it is to
      reuse local sums/contrast and identify which rows/tiles require expensive
      threshold work versus simple row decisions. Any early-out must preserve
      exact output or be reported as an approximate mode.
- [ ] Investigate an algorithmic replacement for local high-pass threshold
      that emits candidate-supporting runs directly: rolling box contrast,
      high-pass box filter, separable mean-minus-source, or integral/rolling
      hybrid. The comparison must include mask equivalence or detection-count
      impact, not timing alone.
- [ ] Build a radical-path comparison bench that runs the current baseline and
      each prototype over the same 200 frames and reports: average/P95/max,
      frames over 3 ms, component/ROI/candidate/detection count deltas, and
      which materialized buffers each path eliminated.

## Hard 3 ms Ceiling Tasks

- [x] Add a strict per-frame summary report that sorts the 200-frame CM5 CSV by
      estimated total, mask time, CCL time, ROI time, merged ROI area, component
      count, and run count. This report is the baseline gate for every task
      below.
      Implemented directly in `video_aruco_component_prefilter` reports. Latest
      CM5 strict report:
      `metrics/current/cm5/component_prefilter_worst_frames_cm5_neon_1280x800_200f.md`.
      Result: estimated total averaged 2.98 ms, P95 3.46 ms, max 6.73 ms. The
      max was frame 186, caused by a 5.05 ms CCL outlier with only 3836
      components and 16435 runs, which means timing tail analysis needs to
      track scheduler/cache noise as well as data-shape cost. Frame 38 remains
      the worst data-shape CCL frame at 7905 components, 25644 runs, and
      1.84 ms CCL.
- [x] Improve the strict per-frame summary further by adding over-threshold
      counts for 2.5 ms, 3.0 ms, 3.5 ms, and 4.0 ms, plus a separate
      non-outlier max that ignores the single slowest frame only for diagnosis.
      The primary pass/fail metric remains the real max.
      Added an `Estimated Total Gate` table to the component-prefilter report.
      Latest CM5 strict run after CCL bbox stat trimming:
      `metrics/current/cm5/component_prefilter_gate_counts_cm5_neon_1280x800_200f.md`.
      Result: 192 frames over 2.5 ms, 85 over 3.0 ms, 5 over 3.5 ms, and
      1 over 4.0 ms. Real max was 5.22 ms and diagnostic max without the
      single slowest frame was 4.00 ms. The slowest frame was frame 13, caused
      by a mask outlier: mask 3.00 ms, CCL 1.18 ms, ROI 1.04 ms.
- [ ] Improve this reporting path further by adding optional repeated-run
      summaries for the same binary/config, so we can distinguish stable
      data-shape tails from one-off OS/cache/timer outliers without weakening
      the single-run gate.
- [x] Improve benchmark reporting generally by adding a compact `tail cause`
      classifier per worst frame: mask-bound, CCL-bound, ROI-bound, or mixed,
      based on which stage exceeds its current target.
      Added report-visible diagnostic feature flags and a `Tail Cause Summary`
      table, plus a `Cause` column in every worst-frame table. This does not
      change the primitive path; it only classifies frames after timing.
      x86 control result:
      `metrics/current/component_prefilter_tail_cause_x86_1280x800_200f.md`.
      Estimated total averaged 875.82 us, maxed at 1.36 ms, and had zero
      frames over 3 ms.
      CM5 result:
      `metrics/current/cm5/component_prefilter_tail_cause_cm5_neon_1280x800_200f.md`.
      Estimated total averaged 2.74 ms, P95 was 3.31 ms, max was 4.31 ms, and
      32 frames exceeded 3 ms. The over-3 ms frames split into 5 mask-bound,
      9 CCL-bound, 4 ROI-bound, 3 mixed, and 11 aggregate-under-stage-target
      frames, proving the remaining ceiling issue is distributed rather than a
      single-stage failure.
- [x] Continue tail-cause reporting by adding a second table that groups
      over-3 ms frames by exact stage combination, e.g. `mask+ccl`,
      `ccl+roi`, or `mask+ccl+roi`, so mixed frames point to concrete paired
      work instead of one broad bucket.
      Added a `Stage Combination` table under `Tail Cause Summary`.
      x86 result:
      `metrics/current/component_prefilter_tail_combo_x86_1280x800_200f.md`.
      CM5 result:
      `metrics/current/cm5/component_prefilter_tail_combo_cm5_neon_1280x800_200f.md`.
      Result: estimated total averaged 2.75 ms, P95 was 3.25 ms, max was
      3.81 ms, and 32 frames exceeded 3 ms. Exact combination split:
      mask-only 3, CCL-only 9, ROI-only 3, mask+CCL 1, mask+ROI 1, CCL+ROI 1,
      mask+CCL+ROI 0, aggregate-under-stage-target 14. This confirms the
      remaining ceiling is mostly distributed; a single-stage fix is unlikely
      to eliminate all over-3 ms frames.
- [ ] Continue the tail-combination path by adding a per-combination worst-frame
      mini-table, so the highest mask-only, CCL-only, ROI-only, and paired
      frames are visible without manually scanning the full worst-frame lists.
- [x] Improve benchmark reporting generally by adding stage-budget slack columns
      per frame: total slack, mask slack, CCL slack, and ROI slack. This should
      make aggregate-under-stage-target frames actionable instead of opaque.
      Added signed slack columns to the CSV output and every worst-frame table.
      Positive slack is remaining budget; negative slack is budget overrun.
      x86 result:
      `metrics/current/component_prefilter_budget_slack_x86_1280x800_200f.md`.
      CM5 result:
      `metrics/current/cm5/component_prefilter_budget_slack_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total averaged 2.71 ms, P95 was 3.20 ms, max was
      3.74 ms, and 27 frames exceeded 3 ms. The slack table shows
      aggregate-under-stage-target frames are real distributed pressure. For
      example frame 121 was 237 us over total while mask, CCL, and ROI each
      still had small positive stage slack.
- [x] Continue the slack-report path by adding an aggregate-under-target table
      sorted by smallest combined slack, so distributed near-threshold frames
      can be optimized separately from clear single-stage failures.
      Added `Aggregate Under-Stage-Target Frames` to the component prefilter
      report. x86 had no over-3 ms frames, so the table correctly stays absent.
      CM5 report:
      `metrics/current/cm5/component_prefilter_reduction_tables_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total was 2.77 ms avg, 3.23 ms P95, 6.69 ms max,
      with 38 frames over 3 ms. Thirteen of those were
      aggregate-under-stage-target frames. The worst aggregate frame was frame
      20: total 3.28 ms, only 279 us over budget, while mask still had 113 us
      slack, CCL 48 us slack, and ROI 11 us slack. This proves some tails need
      broad shaving across multiple stages, not just one obvious fix.
- [ ] Continue the aggregate-slack path by adding a per-frame "smallest
      aggregate cut" helper that reports the minimum uniform percentage drop
      across mask, CCL, and ROI needed to bring each distributed tail under
      3 ms.
- [ ] Improve the stage-budget system generally by adding configurable stage
      targets to the benchmark CLI, so the same report can be run against
      tighter CM5 goals without editing constants.
- [x] Improve benchmark reporting generally by adding a compact per-stage
      required-reduction summary: how much mask, CCL, or ROI would need to drop
      on each over-3 ms frame to pass the hard total gate.
      Added `Required Reduction Summary` and `Best Single Stage To Reduce` to
      the component prefilter report. x86 report:
      `metrics/current/component_prefilter_reduction_tables_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_reduction_tables_cm5_neon_1280x800_200f.md`.
      Result: CM5 total overrun on over-3 ms frames was 1 us min, 290.71 us avg,
      and 3.69 ms max. Stage excess averaged 127.55 us for mask, 75.74 us for
      CCL, and 18.29 us for ROI. The best single stage to reduce was CCL for
      24/38 over-budget frames, mask for 8/38, and ROI for 6/38. The max is
      dominated by a frame-16 mask outlier at 5.03 ms, so max reduction work
      and common-frame reduction work need to be tracked separately.
- [ ] Continue the required-reduction path by adding a "common-tail target"
      summary that excludes only the single slowest diagnostic outlier and
      reports what stage work is needed to make the remaining frames stay under
      3 ms.
- [ ] Improve reduction reporting generally by adding a cumulative savings
      simulator: given hypothetical mask/CCL/ROI reductions in microseconds,
      report how many over-3 ms frames would be fixed without changing the
      underlying detector work.
- [ ] Improve benchmark reporting generally by adding per-frame deltas against
      the previous committed CM5 report when both CSVs are present, so
      regressions are visible without manually comparing files.
- [ ] Add a general benchmark hygiene check that records CM5 CPU frequency,
      governor, temperature, and idle utilization beside each CM5 report so
      outlier frames can be interpreted without weakening the benchmark.
- [ ] Add a reusable candidate-only CCL mode that computes only the component
      data required by the prefilter: bbox, area, run count, and optional extent
      inputs. It must skip general-purpose moments/features and avoid full label
      images. Prove accepted components match the current strict prefilter.
      Partial CCL stat-trim pass: the run-length no-label path already avoids
      moments and full label images, so the first reduction removed redundant
      row-ordered bbox updates from continuing runs (`min_y` never changes
      after component creation and `max_y` is the current scan row). CM5 strict
      result: estimated total moved from 2.98 ms avg / 3.46 ms P95 / 6.73 ms
      max to 2.95 ms avg / 3.48 ms P95 / 5.99 ms max. CCL moved from
      1.30 ms avg / 1.59 ms P95 / 5.05 ms max to 1.28 ms avg / 1.57 ms P95 /
      4.06 ms max. This is a small keepable win, but not enough.
      Reports:
      `metrics/current/component_prefilter_ccl_bbox_update_x86_1280x800_200f.md`
      and
      `metrics/current/cm5/component_prefilter_ccl_bbox_update_cm5_neon_1280x800_200f.md`.
- [ ] Continue the candidate-only CCL path by splitting a named
      `component-stats-only` run-length mode from the general CCL entry point,
      so future work can specialize its state and diagnostics without
      disturbing label-image/component-feature callers.
- [ ] Improve the CCL system in general by adding root-row liveness tracking:
      components that cannot receive more runs after the next row can be
      finalized or rejected earlier, reducing retained provisional state and
      worst-frame scan/finalize pressure.
- [x] Short-circuit CCL component filtering so cheap area/width/height rejects
      run before extent/aspect divisions.
      This preserves filter semantics and helps marker prefilter frames where
      almost every component is rejected by width. x86 output columns through
      rejection counters matched the previous fast-no-report report exactly.
      x86 result:
      `metrics/current/component_prefilter_ccl_filter_short_circuit_x86_1280x800_200f.md`.
      CCL finalize moved from 21.29 us avg / 49.01 us max in the previous
      x86 run to 16.00 us avg / 29.49 us max. Total timing was noisy locally.
      CM5 result:
      `metrics/current/cm5/component_prefilter_ccl_filter_short_circuit_cm5_neon_1280x800_200f.md`.
      CCL finalize moved from 38.15 us avg / 77.15 us max to 31.34 us avg /
      51.63 us max. Estimated total moved from 2.78 ms avg / 3.96 ms max /
      34 frames over 3 ms to 2.77 ms avg / 3.87 ms max / 35 frames over
      3 ms. Keepable for finalize pressure, but it does not solve the ceiling.
- [x] Continue the CCL filter path by specializing the common prefilter case
      into a named width-first component predicate that avoids constructing a
      full `Component` for components already known to fail width/height.
      Completed the hot-path-safe part by moving the run-length online filter
      to raw component stats before materializing the public `Component`.
      Width, height, area, extent, and aspect are offset-invariant, so the
      accepted component set is preserved while rejected components avoid the
      full public component construction. Local proof:
      `metrics/current/component_prefilter_ccl_prefilter_stats_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_ccl_prefilter_stats_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. x86
      measured 909.84 us avg / 1.13 ms P95 / 1.52 ms max total and
      402.04 us avg / 500.23 us P95 / 626.70 us max CCL. CM5 measured
      2.78 ms avg / 3.27 ms P95 / 3.83 ms max total with 38 frames over
      3 ms. CM5 CCL measured 1.15 ms avg / 1.40 ms P95 / 1.67 ms max, with
      finalize at 28.06 us avg / 37.65 us P95 / 45.56 us max. This is a
      keepable small cleanup, but the remaining CCL cost is scan-dominated.
- [x] Continue the CCL prefilter-stats path by splitting
      `component_stats_match_filter` into an explicit width/height/area
      first helper plus optional extent/aspect helper, so the common reject
      path has the least possible branch and division footprint.
      Tested and rejected. Splitting the helper made the code shape clearer,
      but did not move the hot path in the right direction on CM5, so the code
      was reverted and only the evidence was kept. Local proof:
      `metrics/current/component_prefilter_ccl_filter_size_gate_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_ccl_filter_size_gate_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. x86
      measured 917.20 us avg / 1.12 ms P95 / 1.43 ms max total and
      403.57 us avg / 497.47 us P95 / 610.46 us max CCL, but CM5 regressed
      to 2.80 ms avg / 3.34 ms P95 / 3.92 ms max total with 44 frames over
      3 ms. CM5 CCL finalize worsened to 36.56 us avg / 49.94 us P95 /
      62.85 us max, so this split is not keepable as implemented.
- [ ] Continue the CCL prefilter-stats path by trying an inline
      size-only rejection block directly in the run-length finalize loop,
      avoiding an extra helper boundary while preserving the early
      width/height/area reject.
- [ ] Improve CCL filter measurement generally by adding a tiny isolated
      finalize/filter microbench over recorded provisional component stats, so
      sub-50 us changes can be judged with less full-pipeline noise.
- [ ] Improve the CCL filter system generally by adding an accepted-component
      construction helper that is shared by online, banded, and fallback CCL
      paths, keeping label assignment and bbox offset semantics identical.
- [ ] Improve CCL generally by reducing run scan cost on frame 38: investigate
      row-run carry state and overlap-loop branch layout, since scan remains
      about 1.77 ms max on CM5 while finalization is now only about 52 us max.
      Tried and rejected one four-connectivity overlap scanner rewrite that
      made zero/single overlap direct fast paths and only scanned extra
      overlaps for the multi-overlap case. The x86 count-baseline proof stayed
      clean, but timing worsened before CM5 was worth spending another cycle.
      Local rejected proof:
      `metrics/current/component_prefilter_ccl_four_direct_overlap_x86_1280x800_200f.md`.
      Result: x86 total worsened to 946.18 us avg / 1.17 ms P95 / 1.53 ms max,
      and CCL worsened to 409.58 us avg / 511.06 us P95 / 627.24 us max.
      The code was reverted. This suggests the current counted scan loop is
      friendlier to branch prediction/codegen than the direct fast-path split.
- [ ] Continue the CCL overlap-layout path by testing a smaller change that
      preserves the current single scan loop but stores `previous_runs` fields
      into local arrays or cached locals before the branch-heavy overlap loop.
- [x] Improve CCL scan measurement generally by running a metrics build with
      `ccl-substage-timing` for the current path and rejected overlap-layout
      variants, so row scanning, overlap resolve, and stat update are separated
      before further scanner rewrites.
      Completed for the current path. This is diagnostic-only because the
      timing probes intentionally make the pipeline much slower. Local proof:
      `metrics/current/component_prefilter_ccl_substage_current_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_ccl_substage_current_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. On x86
      with instrumentation, CCL scan was 3.21 ms avg / 4.07 ms P95 / 4.76 ms
      max; row scan was 469.56 us avg, overlap resolve 398.50 us avg,
      component stats 412.19 us avg, and run emit 367.45 us avg. On CM5 with
      instrumentation, CCL scan was 6.79 ms avg / 8.44 ms P95 / 9.85 ms max;
      row scan was 1.12 ms avg / 1.36 ms P95 / 1.54 ms max, overlap resolve
      807.72 us avg / 1.02 ms P95 / 1.19 ms max, component stats 770.22 us
      avg / 959.94 us P95 / 1.27 ms max, and run emit 705.12 us avg /
      883.34 us P95 / 1.03 ms max. The next real scan work should target row
      scanning first, then overlap/stat updates; direct overlap fast-path
      splitting was already rejected locally.
- [x] Continue the CCL substage path by optimizing row scan/foreground-run
      discovery specifically, since CM5 instrumentation shows it is the largest
      measured scan bucket.
      Tried and rejected an AArch64 unaligned `u64` word scanner as a simpler
      alternative to the current NEON reduction/movemask foreground-run
      scanner. The code was reverted because the device result was clearly
      worse. CM5 rejected report:
      `metrics/current/cm5/component_prefilter_ccl_neon_word_scan_cm5_1280x800_200f.md`.
      Result: CCL worsened to 1.39 ms avg / 1.69 ms P95 / 2.01 ms max, CCL
      scan worsened to 1.36 ms avg / 1.65 ms P95 / 1.96 ms max, and estimated
      total worsened to 3.03 ms avg / 3.55 ms P95 / 4.20 ms max with
      104 frames over 3 ms. The current NEON row scanner remains the better
      baseline.
- [ ] Continue the CCL row-scan path by testing a narrower NEON change:
      keep the existing vector scan but replace the weighted `zero_byte_mask`
      with a cheaper lane-narrowing or pairwise-mask construction.
- [ ] Improve CCL row-scan generally by adding a row-scan-only fixture bench
      over recorded mask rows, so NEON scanner variants can be judged without
      full CCL pipeline noise.
- [ ] Improve CCL scan generally by reducing component stat update writes in
      the single-overlap path, since stat update is the second/third largest
      measured bucket and is hit by most runs.
      Tried and rejected replacing the unconditional `min`/`max` expressions
      in `merge_compact_run_into_component` with explicit conditional stores.
      The code was reverted because local timing moved the wrong direction
      before a CM5 run was justified. Local rejected proof:
      `metrics/current/component_prefilter_ccl_stat_branch_bounds_x86_1280x800_200f.md`.
      Result: x86 total worsened to 971.55 us avg / 1.18 ms P95 / 1.51 ms max,
      and CCL worsened to 447.58 us avg / 558.33 us P95 / 658.08 us max.
      The compiler's current branchless min/max shape is better for this
      fixture than branchy conditional stores.
- [ ] Continue the CCL stat-update path by testing a root-local current-row
      cache that batches area/min/max updates for repeated single-overlap runs
      touching the same component on one row.
- [ ] Improve CCL stat-update generally by adding counters for bbox-expanding
      versus bbox-contained continuing runs, so write-reduction ideas are
      based on actual expansion frequency.
- [x] Specialize the hot run-length CCL overlap path for four-connectivity.
      This removes the generic connectivity match and saturating edge expansion
      from the common prefilter path while preserving the existing generic
      eight-connectivity path. x86 output columns through rejection counters
      matched the previous CCL short-circuit report exactly.
      x86 result:
      `metrics/current/component_prefilter_ccl_four_overlap_x86_1280x800_200f.md`.
      CCL moved from 455.36 us avg / 683.43 us max to 404.75 us avg /
      615.31 us max, and CCL scan moved from 438.94 us avg / 657.44 us max
      to 389.27 us avg / 590.42 us max.
      CM5 result:
      `metrics/current/cm5/component_prefilter_ccl_four_overlap_cm5_neon_1280x800_200f.md`.
      Estimated total moved from 2.77 ms avg / 3.31 ms P95 / 3.87 ms max /
      35 frames over 3 ms to 2.67 ms avg / 3.16 ms P95 / 3.69 ms max /
      23 frames over 3 ms. CCL moved from 1.24 ms avg / 1.82 ms max to
      1.17 ms avg / 1.72 ms max.
- [ ] Continue the four-connectivity CCL path by splitting the row loop into
      explicit four- and eight-connectivity scan loops, so the hot four-connect
      path does not branch per emitted run.
- [x] Improve the CCL system generally by adding a run-overlap micro-report for
      frame 38 that counts previous-index advances, overlap scan iterations,
      path-compression calls, and union calls without enabling per-run timers
      in the normal gate.
      Completed the first diagnostic split using the existing gated
      `ccl-substage-timing` path, now forwardable from `eidos-benches`.
      CM5 diagnostic result:
      `metrics/current/cm5/component_prefilter_ccl_substage_diag_cm5_neon_1280x800_200f.md`.
      This is not a production gate because per-run `Instant::now()` calls make
      CCL about 6x slower. It still showed the useful shape: row scan averaged
      1.14 ms, run emit 712.67 us, overlap resolve 803.83 us, component stats
      798.17 us, filter 168.16 us, and final compact 215.25 us in the
      diagnostic build. The next real CCL work should target scan/overlap/stat
      work, not final filtering.
- [x] Continue CCL overlap diagnostics with cheap counters instead of timers:
      previous-index advances, previous-run scan iterations, root-find calls,
      union attempts, and actual parent rewrites. This should be low overhead
      enough to run on the normal CM5 gate.
      Added production-path counters to `ConnectedComponentsDiagnostics` and
      the component-prefilter report. Unlike the gated `ccl-substage-timing`
      report, this does not use per-run timers.
      x86 result:
      `metrics/current/component_prefilter_ccl_overlap_counters_x86_1280x800_200f.md`.
      CM5 result:
      `metrics/current/cm5/component_prefilter_ccl_overlap_counters_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total averaged 2.73 ms, P95 was 3.23 ms, max was
      3.81 ms, and 29 frames exceeded 3 ms. Per frame, CCL averaged
      17,559 runs, 16,741 previous-index advances, 13,261 overlap scan
      iterations, 13,838 root finds, 577 union attempts, and 519 actual parent
      rewrites. The counters are keepable as normal-gate diagnostics and show
      that overlap scan/root-find work is the next CCL target.
- [x] Continue the CCL counter path by adding worst-frame counter columns to
      the per-frame CSV/report rows, so frame 38 and other tails can be tied
      directly to overlap iterations, root finds, and parent rewrites.
      Added run count, previous-index advances, overlap scan iterations, root
      finds, union attempts, and parent rewrites to every worst-frame table and
      to the CSV row output.
      x86 result:
      `metrics/current/component_prefilter_ccl_frame_counters_x86_1280x800_200f.md`.
      CM5 result:
      `metrics/current/cm5/component_prefilter_ccl_frame_counters_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total averaged 2.74 ms, P95 was 3.20 ms, max was
      5.99 ms, and 31 frames exceeded 3 ms. The max was a one-off ROI tail on
      frame 22: ROI 3.84 ms while CCL was only 1.19 ms and counters were normal
      for that frame. Frame 38 remained the data-shape CCL tail with 25,644
      runs, 24,793 previous-index advances, 17,796 overlap/root-find iterations,
      and 551 parent rewrites.
- [ ] Continue the CCL frame-counter path by adding a compact correlation table
      for the top CCL frames: CCL time versus runs, overlap iterations, root
      finds, and parent rewrites.
- [ ] Improve the report system generally by adding an outlier annotation that
      separates one-off scheduler/cache spikes from data-shape tails when a
      stage time is high but its counters are ordinary.
- [x] Improve CCL generally by testing a root-find reduction pass that reuses
      the first overlap root across merge scans and avoids redundant root
      lookups when the previous label is already equal to the current root.
      Kept. Multi-overlap runs now carry the current root through union attempts
      and only look up the right-side root, removing one root find per union
      attempt while preserving component-stat merging semantics.
      x86 result:
      `metrics/current/component_prefilter_ccl_root_reuse_x86_1280x800_200f.md`.
      CM5 result:
      `metrics/current/cm5/component_prefilter_ccl_root_reuse_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total averaged 2.71 ms, P95 was 3.22 ms, max was
      3.74 ms, and 28 frames exceeded 3 ms. CCL averaged 1.18 ms and maxed at
      1.72 ms. Root finds dropped from 13,838 avg / 18,404 max to 13,261 avg /
      17,796 max, matching the union-attempt count removed from the hot path.
- [x] Continue the root-reuse path by checking whether single-overlap runs whose
      label parent is already canonical can avoid path-compression writes or use
      a cheaper root check before full `find_label_u16`.
      Kept. Added a cheap canonical-parent check before the full u16
      path-compression walk and used it for single-overlap roots, first
      multi-overlap roots, and right-side union roots. This preserves the
      logical root-find counters and component output but avoids the second
      compression loop for already-canonical labels.
      x86 result:
      `metrics/current/component_prefilter_ccl_single_root_fast_x86_1280x800_200f.md`.
      CM5 result:
      `metrics/current/cm5/component_prefilter_ccl_single_root_fast_cm5_neon_1280x800_200f.md`.
      Result: x86 estimated total averaged 846.87 us and CCL averaged
      399.64 us. CM5 estimated total averaged 2.70 ms, P95 was 3.20 ms, max
      was 4.36 ms, and frames over 3 ms dropped from 38 in the previous report
      to 25. CM5 CCL averaged 1.19 ms, P95 was 1.44 ms, and max was 1.81 ms.
      This is keepable because counts stayed identical: 4,355.54 components
      avg, 7.54 prefiltered avg, and 0.94 detections avg.
- [x] Continue the root-fast path by adding a diagnostics-only canonical-parent
      counter for full reports, so we can prove how often the cheap branch wins
      without enabling per-run timers.
      Kept behind `ccl-root-hit-diagnostics`. The diagnostic build records
      canonical hits and full walks, while the normal build leaves those fields
      at zero so the standard performance gate does not pay per-root counter
      increments. x86 diagnostic report:
      `metrics/current/component_prefilter_ccl_root_hit_counts_x86_1280x800_200f.md`.
      CM5 diagnostic report:
      `metrics/current/cm5/component_prefilter_ccl_root_hit_counts_cm5_neon_1280x800_200f.md`.
      Normal gated x86 report:
      `metrics/current/component_prefilter_ccl_root_hit_gated_normal_x86_1280x800_200f.md`.
      Result: the diagnostic run proved the current root fast path is valid:
      13,237.51 average canonical hits per frame versus only 23.68 full walks,
      roughly 99.8% canonical. The CM5 diagnostic run was slower and noisier
      because of the extra counter increments, so this stays diagnostic-only.
- [x] Continue the root-fast measurement path by making the report explicitly
      print whether `ccl-root-hit-diagnostics` is active, matching the existing
      substage timing feature table.
      Kept. The component-prefilter report now lists
      `ccl-root-hit-diagnostics` alongside `ccl-substage-timing` and
      `threshold-substage-timing`, so diagnostic root-hit reports are visibly
      separate from normal speed-gate reports. x86 diagnostic report:
      `metrics/current/component_prefilter_ccl_root_hit_feature_table_x86_1280x800_200f.md`.
      CM5 diagnostic report:
      `metrics/current/cm5/component_prefilter_ccl_root_hit_feature_table_cm5_neon_1280x800_200f.md`.
      Result: both reports show `ccl-root-hit-diagnostics | true`; CM5
      diagnostic total was 2.72 ms avg, 3.17 ms P95, 3.84 ms max, and
      27 frames over 3 ms. Root-hit counts stayed at 13,237.51 canonical hits
      avg versus 23.68 full walks avg.
- [x] Continue the root-hit visibility path by making root canonical/full-walk
      rows print only when `ccl-root-hit-diagnostics` is active, while keeping
      the CSV schema stable for historical comparisons.
      Kept. Normal reports no longer print zero-valued
      `run_length_root_canonical_hits` or `run_length_root_full_walks` rows,
      while diagnostic reports still print them. The CSV schema remains
      unchanged. Normal x86 report:
      `metrics/current/component_prefilter_ccl_root_rows_hidden_x86_1280x800_200f.md`.
      Result: `ccl-root-hit-diagnostics | false` and no root-hit rows are
      present in the count table.
- [ ] Continue root-hit visibility by applying the same active-feature-aware
      hiding to any future diagnostic-only counters, so normal reports do not
      accumulate misleading zero rows.
- [ ] Improve report schema hygiene generally by adding a schema-version field
      to CSV output so stable-column and hidden-Markdown decisions are explicit.
- [x] Improve diagnostic reporting generally by adding a short "diagnostic
      overhead warning" line when any timing-affecting diagnostic feature is
      active, so reports cannot be mistaken for production timing artifacts.
      Kept. Reports now print a blockquote warning when any component-prefilter
      diagnostic feature is active. Diagnostic x86 report:
      `metrics/current/component_prefilter_ccl_diagnostic_warning_x86_1280x800_200f.md`.
      Result: the report shows `ccl-root-hit-diagnostics | true`, prints the
      diagnostic warning, and retains the root-hit rows: 13,237.51 canonical
      hits avg and 23.68 full walks avg.
- [ ] Continue diagnostic warnings by adding the active diagnostic feature list
      to the warning text, so the reader sees exactly which feature may affect
      timing without scanning the table.
- [ ] Improve diagnostic discipline generally by adding a comparison note in
      generated reports when the selected output filename contains `diagnostic`
      or a known diagnostic feature is active.
- [ ] Improve CCL measurement generally by adding a low-overhead "counter
      profile" preset that enables root-hit diagnostics and other cheap CCL
      counters in one named benchmark configuration, separate from the normal
      speed gate.
- [x] Improve CCL root handling generally by testing whether union can skip the
      right-root lookup when `parents[right]` is already equal to the current
      left root, preserving exact component merges and counters.
      Rejected. The conservative fast check was correct under unit tests, but
      it did not improve the hot path locally. x86 report:
      `metrics/current/component_prefilter_ccl_union_parent_skip_x86_1280x800_200f.md`.
      Result: estimated total was 846.33 us avg, but CCL worsened slightly to
      402.22 us avg versus 399.64 us in the kept canonical-root pass. The tiny
      total movement came from ROI/mask noise, so the code change was reverted.
- [ ] Continue root handling by measuring canonical-parent hit rate first, then
      only add any deeper root shortcut if the counter proves it would fire
      often enough to beat the extra branch cost.
- [ ] Improve CCL generally by checking whether parent-label storage layout can
      reduce cache pressure, for example separating hot parent ids from colder
      component stats while preserving the current no-label-image output.
- [x] Improve CCL generally by testing a row-level previous-run cursor cache so
      adjacent current runs can skip more of the previous row without repeated
      range checks.
      Kept as a direct-index overlap scan cleanup. The existing row cursor was
      already correct and useful, so this pass removed repeated slice `.get()`
      / `Option` checks from the hot previous-run advance, overlap scan, and
      merge scan loops. It preserves the same monotonic cursor and does not
      change accepted components or detections.
      x86 result:
      `metrics/current/component_prefilter_ccl_direct_index_overlap_x86_1280x800_200f.md`.
      CM5 first result:
      `metrics/current/cm5/component_prefilter_ccl_direct_index_overlap_cm5_neon_1280x800_200f.md`.
      CM5 rerun:
      `metrics/current/cm5/component_prefilter_ccl_direct_index_overlap_cm5_neon_rerun_1280x800_200f.md`.
      Result: CM5 rerun estimated total was 2.68 ms avg, 3.17 ms P95, 3.68 ms
      max, and 27 frames over 3 ms. CCL improved to 1.14 ms avg, 1.39 ms P95,
      and 1.67 ms max. Counts stayed identical: 4,355.54 components avg,
      7.54 prefiltered avg, 7.50 ROIs avg, and 0.94 detections avg.
- [x] Continue the direct-index overlap path by splitting the common overlap
      scan into a tiny helper returning `(overlap_count, first_label, end_scan)`
      and checking whether that reduces duplicated code without costing cycles.
      Rejected. The helper version preserved unit tests, but it cost CCL time
      on the local gate. x86 report:
      `metrics/current/component_prefilter_ccl_overlap_helper_x86_1280x800_200f.md`.
      Result: CCL worsened from 397.75 us avg on the direct-index version to
      404.21 us avg with the helper. Total looked better only because mask/ROI
      timing noise moved, so the helper code was reverted and the direct inline
      loops remain.
- [x] Continue the direct-index overlap path by testing a more mechanical
      codegen hint only, such as `#[inline(always)]` on the two assignment
      functions, without changing loop structure.
      Rejected. The attribute-only change passed tests, but CM5 did not
      improve. x86 report:
      `metrics/current/component_prefilter_ccl_assign_inline_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_ccl_assign_inline_cm5_neon_1280x800_200f.md`.
      Result: local CCL averaged 393.00 us, but CM5 CCL was 1.17 ms avg,
      1.43 ms P95, and 1.70 ms max versus the direct-index rerun at 1.14 ms
      avg, 1.39 ms P95, and 1.67 ms max. The attributes were reverted.
- [x] Continue the direct-index overlap path by checking generated code size or
      instruction count for the assignment functions before trying further
      codegen hints.
      Completed. Report:
      `metrics/current/ccl_assignment_codegen_report.md`. x86 generated
      assembly emitted `assign_compact_run_label_with_components` as an
      out-of-line symbol with 238 instruction-looking lines and one call from
      online CCL. AArch64/NEON emitted the same generic symbol with 208
      instruction-looking lines and one call from online CCL. The four-way
      specialization did not appear as a separate symbol on either target,
      suggesting it is already inlined/folded. Decision: no more blind inline
      hints; prior forced inline already regressed CM5 CCL from 1.14 ms avg to
      1.17 ms avg.
- [x] Continue the direct-index overlap path by inspecting whether the generic
      eight-connected assignment can be split into a cold multi-overlap helper
      while keeping the zero/single overlap path local.
      Rejected and reverted. The narrower helper preserved counts, but local
      timing regressed. Report:
      `metrics/current/component_prefilter_ccl_cold_multi_overlap_x86_1280x800_200f.md`.
      Result: zero count mismatches, but estimated total was 884.80 us avg /
      1.14 ms P95 / 1.50 ms max versus the recent fail-flag baseline at
      871.05 us avg / 1.04 ms P95 / 1.51 ms max. No CM5 run was performed
      because the local gate did not show a useful win.
- [x] Continue the direct-index path by checking whether multi-overlap frequency
      is high enough on frame 38 to justify any further union-loop work.
      Completed. Report:
      `metrics/current/ccl_multi_overlap_frequency_report.md`. Frame 38 had
      25,644 runs, 17,796 overlap iterations/root finds, but only 608 union
      attempts. Top over-3ms frames show the same shape: hundreds of unions
      versus tens of thousands of runs/root finds. Decision: do not spend the
      next pass on multi-overlap union-loop extraction.
- [x] Continue the frame-38 CCL path by measuring how many root finds are
      canonical hits versus full walks on frame 38 specifically.
      Completed with `ccl-root-hit-diagnostics`. Report:
      `metrics/current/ccl_root_hit_frame38_report.md`. CM5 frame 38 had
      17,796 root finds, 17,766 canonical hits, and only 30 full walks. Across
      the 200-frame fixture, 2,647,503 of 2,652,238 root finds were canonical
      hits, about 99.82%. Since `find_label_u16_counted` already has an inline
      canonical fast path, the next root-related target is fewer root-find calls,
      not another canonical-find speed tweak.
- [x] Continue the root-find path by testing whether single-overlap canonical
      roots can skip path-compression helper calls without changing diagnostics
      or correctness.
      Rejected and reverted. The direct canonical-parent expansion preserved
      counts, but local diagnostic timing regressed to 899.62 us avg /
      1.11 ms P95 / 1.38 ms max. Report:
      `metrics/current/component_prefilter_root_direct_canonical_x86_1280x800_200f.md`.
      Decision: keep `find_label_u16_counted`; it already has the inline
      canonical fast path, and call-site expansion made codegen worse.
- [ ] Continue root-find reduction by checking whether root finds can be
      avoided entirely for labels whose component was allocated on the previous
      row and has not been unioned.
- [ ] Improve CCL generally by adding a cheap per-root "was unioned" marker
      experiment to determine if canonical labels can be proven without reading
      the parent table on every single-overlap run.
- [ ] Improve CCL generally by adding per-frame root canonical/full-walk columns
      to standard reports only when diagnostics are enabled, keeping production
      reports compact.
- [x] Improve CCL generally by adding per-frame overlap-class counters to the
      report table so zero/single/multi overlap ratios are visible without
      enabling heavier diagnostics.
      Completed. `video_aruco_component_prefilter` now emits per-frame
      `zero_overlap_runs`, `single_overlap_runs`, and `multi_overlap_runs` in
      CSV and worst-frame tables. Local proof report:
      `metrics/current/component_prefilter_overlap_columns_x86_1280x800_200f.md`
      had zero count mismatches. CM5 report:
      `metrics/current/cm5/component_prefilter_overlap_columns_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total was 2.65 ms avg / 3.12 ms P95 / 3.70 ms max,
      22 frames over 3 ms. Frame 38 had 8,456 zero-overlap runs, 16,653
      single-overlap runs, and 535 multi-overlap runs.
- [x] Continue overlap-counter work by adding a compact per-frame ratio summary
      for the worst total frame so the report does not require manual CSV
      inspection.
      Completed. Reports now include `Worst Total Frame Overlap Mix`. Local
      proof report:
      `metrics/current/component_prefilter_overlap_summary_x86_1280x800_200f.md`
      had zero count mismatches. CM5 report:
      `metrics/current/cm5/component_prefilter_overlap_summary_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total was 2.70 ms avg / 3.17 ms P95 / 3.71 ms max,
      26 frames over 3 ms. Worst total frame was frame 38 with 25,644 runs:
      32.97% zero-overlap, 64.93% single-overlap, 2.08% multi-overlap.
- [x] Continue overlap-summary work by adding the same compact ratio table for
      the worst CCL frame, not only the worst total frame.
      Completed. Reports now include both `Worst Total Frame Overlap Mix` and
      `Worst CCL Frame Overlap Mix`. Local proof report:
      `metrics/current/component_prefilter_overlap_dual_summary_x86_1280x800_200f.md`
      had zero count mismatches. On the local run both worst-total and
      worst-CCL were frame 38, with 32.97% zero-overlap, 64.93%
      single-overlap, and 2.08% multi-overlap.
- [x] Continue overlap-summary work by adding the worst ROI frame's overlap mix
      to see whether ROI tails correlate with the same component shape.
      Completed. Reports now include `Worst ROI Frame Overlap Mix`. Local proof:
      `metrics/current/component_prefilter_worst_frame_attribution_x86_1280x800_200f.md`
      had zero count mismatches. CM5 report:
      `metrics/current/cm5/component_prefilter_worst_frame_attribution_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total was 2.66 ms avg / 3.13 ms P95 / 3.94 ms max,
      18 frames over 3 ms. Worst ROI frame was frame 3, not frame 38, with
      18,003 runs, 13 ROIs, 51,782 ROI pixels, and 79.24% single-overlap runs.
- [x] Improve CCL/ROI attribution generally by adding a small table that shows
      worst total, worst CCL, and worst ROI frames side by side.
      Completed. The new `Worst Frame Attribution` table shows total/CCL/ROI
      stages, run mix, ROI count/area, and component count for each worst-frame
      category. On CM5, worst total and worst ROI were frame 3, while worst CCL
      was frame 38, which means ROI tail work and CCL tail work should be
      treated as separate targets.
- [x] Continue ROI-tail attribution by adding ROI count, ROI area, and candidate
      quad count to the compact worst-ROI overlap table.
      Completed. Compact overlap mix tables now include `ROIs`, `ROI Area`,
      and `Quads`. Local proof report:
      `metrics/current/component_prefilter_roi_context_summary_x86_1280x800_200f.md`
      had zero count mismatches. Worst local ROI frame was frame 3 with
      13 ROIs, 51,782 ROI pixels, and 2 candidate quads.
- [ ] Continue ROI-tail attribution by adding contour-substage timing inside
      ROI processing, gated behind diagnostics, to separate ROI scan from quad
      extraction and decode setup.
- [ ] Improve ROI generally by adding a report table of ROI area distribution
      for worst ROI frames, so merge/pad policy can be tuned without dropping
      valid ROIs.
- [x] Improve pipeline attribution generally by adding a report section that
      lists frames where ROI is the largest stage, sorted by ROI time.
      Completed. Reports now include `ROI-Largest Frames`, sorted by ROI time
      among frames where ROI is at least as large as mask and CCL. Local proof
      report:
      `metrics/current/component_prefilter_roi_largest_frames_x86_1280x800_200f.md`
      had zero count mismatches. The local top ROI frame was frame 3 with
      570 us ROI time, 13 ROIs, and 51,782 ROI pixels; this points at merged
      ROI area as the primary ROI-tail correlate.
- [x] Continue ROI attribution by adding average pixels per ROI and max ROI
      area to the ROI-largest table.
      Completed. `ROI-Largest Frames` now includes `Avg ROI Area` beside the
      existing max ROI area, making repeated medium-ROI pressure visible without
      manual CSV math. Local proof:
      `metrics/current/component_prefilter_roi_largest_avg_area_x86_1280x800_200f.md`.
      Result: count comparison stayed clean with zero mismatches; estimated
      total was 906.82 us avg / 1.11 ms P95 / 1.44 ms max on this local
      diagnostic run.
- [x] Continue the ROI-largest table path by adding zero-quad ROI count and
      zero-quad area share to the same rows, so expensive ROI-largest frames
      show how much of their area produced no candidates.
      Completed. `ROI-Largest Frames` now includes `Zero-Quad ROIs` and
      `Zero-Quad Area %`, tying ROI-largest tails directly to no-candidate
      search area in the same table. Local proof:
      `metrics/current/component_prefilter_roi_largest_zero_quad_x86_1280x800_200f.md`.
      Result: count comparison stayed clean with zero mismatches; estimated
      total was 913.22 us avg / 1.15 ms P95 / 2.03 ms max on this local
      diagnostic run.
- [x] Continue the ROI-largest zero-quad path by adding zero-quad time share to
      the same rows, so area-heavy no-candidate frames can be separated from
      genuinely slow contour traversal frames.
      Completed. `ROI-Largest Frames` now includes `Zero-Quad Time %` beside
      zero-quad area share. Local proof:
      `metrics/current/component_prefilter_roi_largest_zero_quad_time_x86_1280x800_200f.md`.
      Result: count comparison stayed clean with zero mismatches; estimated
      total was 916.48 us avg / 1.16 ms P95 / 1.42 ms max on this local
      diagnostic run.
- [x] Continue the ROI-largest zero-quad-time path by adding the same
      zero-quad time and area shares to `Worst Frame Attribution`, so total,
      CCL, and ROI tail rows share the same context.
      Completed. `Worst Frame Attribution` now includes zero-quad ROI count,
      zero-quad area share, and zero-quad time share for the worst total, CCL,
      and ROI frames. Local proof:
      `metrics/current/component_prefilter_worst_attribution_zero_quad_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_worst_attribution_zero_quad_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      estimated total was 2.81 ms avg / 3.40 ms P95 / 3.95 ms max, with 44
      frames over 3 ms. Worst total frame 49 spent 83.29% of ROI time on
      zero-quad ROIs covering 91.53% of merged ROI area. Worst ROI frame 3
      spent 85.43% of ROI time on zero-quad ROIs covering 96.59% of merged
      ROI area. This reinforces that ROI speed work needs to reduce common
      no-candidate scanning/setup, not drop regions.
- [x] Continue the worst-attribution zero-quad path by adding zero-quad context
      to the top 20 total-frame rows, so we can see whether the whole over-3ms
      set has the same no-candidate shape as the worst three rows.
      Completed. All worst-frame tables now include zero-quad ROI count,
      zero-quad area share, and zero-quad time share. Local proof:
      `metrics/current/component_prefilter_top_frames_zero_quad_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_top_frames_zero_quad_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      estimated total was 2.78 ms avg / 3.33 ms P95 / 3.83 ms max, with 37
      frames over 3 ms. The top over-budget frames mostly have high
      no-candidate ROI work: frame 38 had 93.05% zero-quad ROI area and
      84.30% zero-quad ROI time; frame 3 had 96.59% and 85.72%; frame 116 had
      100.00% and 84.01%. This gives a concrete non-dropping target for ROI
      speed work: reduce common zero-quad scan/setup cost.
- [x] Continue the top-frame zero-quad path by adding a compact summary over
      only frames above 3 ms: average zero-quad area share, average zero-quad
      time share, and count of frames above 75% zero-quad time.
      Completed. `Tail Cause Summary` now includes an `Over-3ms Zero-Quad ROI
      Summary` when any frames exceed the 3 ms gate. Local proof:
      `metrics/current/component_prefilter_over3_zero_quad_summary_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_over3_zero_quad_summary_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      estimated total was 2.82 ms avg / 3.36 ms P95 / 6.91 ms max, with 45
      frames over 3 ms. The max was a CCL outlier, but the over-budget
      zero-quad shape is still clear: over-3ms frames averaged 75.43%
      zero-quad ROI area and 70.14% zero-quad ROI time; 27/45 had at least
      75% zero-quad area and 19/45 had at least 75% zero-quad time. This
      confirms no-candidate ROI scan/setup is broad enough to keep as a primary
      speed target.
- [x] Continue the over-3ms zero-quad summary by splitting it by tail cause
      (`roi_bound`, `ccl_bound`, `mask_bound`, `mixed`, aggregate) so ROI work
      can be separated from frames whose primary overrun is elsewhere.
      Completed. The `Over-3ms Zero-Quad ROI Summary` now includes rows for
      mask-bound, CCL-bound, ROI-bound, mixed, and aggregate-under-stage-target
      frames. Local proof:
      `metrics/current/component_prefilter_zero_quad_by_cause_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_zero_quad_by_cause_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      estimated total was 2.79 ms avg / 3.30 ms P95 / 4.20 ms max, with 36
      frames over 3 ms. Over-budget frames averaged 74.67% zero-quad ROI area
      and 69.36% zero-quad ROI time. The split shows this is not limited to
      ROI-bound frames: CCL-bound frames averaged 88.09% zero-quad area and
      77.97% zero-quad time, while mixed frames averaged 93.55% and 83.62%.
      That keeps no-candidate ROI work as a broad target even when the primary
      stage overrun is CCL or mixed.
- [x] Continue the zero-quad-by-cause path by adding per-cause average ROI
      count and average merged ROI area, so the report distinguishes many
      small zero-quad ROIs from fewer large zero-quad ROIs.
      Completed. The per-cause over-3ms zero-quad summary now includes average
      ROI count, merged ROI area, and zero-quad ROI count. Local proof:
      `metrics/current/component_prefilter_zero_quad_cause_roi_shape_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_zero_quad_cause_roi_shape_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      estimated total was 2.82 ms avg / 3.41 ms P95 / 5.14 ms max, with 45
      frames over 3 ms. ROI-bound frames averaged 10.30 ROIs and 39,008 merged
      ROI pixels, while CCL-bound frames averaged 8.57 ROIs and 17,773 merged
      ROI pixels but much higher zero-quad area/time shares: 89.79% and
      78.83%. This says ROI-bound tails need area-scan reduction, while
      CCL-bound/mixed frames still benefit from reducing no-candidate ROI
      setup/scan overhead.
- [x] Continue the per-cause ROI-shape path by adding per-cause maximum merged
      ROI area and maximum zero-quad time share, so outliers are visible next
      to averages.
      Completed. The per-cause over-3ms zero-quad summary now includes
      `Max Merged Area` and `Max Zero-Quad Time`, which makes per-cause
      outliers visible beside average ROI shape. Local proof:
      `metrics/current/component_prefilter_zero_quad_cause_maxima_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_zero_quad_cause_maxima_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      estimated total was 2.79 ms avg / 3.29 ms P95 / 3.92 ms max, with
      44 frames over 3 ms. ROI-bound frames averaged 39,203.82 merged ROI
      pixels and maxed at 57,681 px, while aggregate-under-target frames
      maxed at 44,015 px. Max zero-quad time share stayed high in every
      bucket: 78.18% mask-bound, 88.64% CCL-bound, 85.75% ROI-bound,
      83.70% mixed, and 86.47% aggregate. This keeps no-candidate ROI
      scan/setup as a cross-cause target rather than one isolated ROI outlier.
- [x] Continue the per-cause maxima path by adding the frame id for each
      per-cause max merged-area and max zero-quad-time outlier, so follow-up
      debugging can jump straight to the exact frame.
      Completed. The per-cause zero-quad table now includes `Max Area Frame`
      and `Max Time Frame` beside the maxima. Local proof:
      `metrics/current/component_prefilter_zero_quad_cause_max_frames_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_zero_quad_cause_max_frames_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.81 ms avg / 3.38 ms P95 / 4.50 ms max,
      with 38 frames over 3 ms. The frame ids now point to concrete ROI-shape
      outliers: ROI-bound max merged area is frame 121 at 57,681 px, while
      ROI-bound max zero-quad time share is frame 3 at 85.52%. CCL-bound max
      zero-quad share is frame 30 at 88.46%, and mixed max zero-quad share is
      frame 37 at 91.65%. This makes the next ROI debug pass frame-specific
      without changing any benchmark work or count semantics.
- [x] Continue the per-cause max-frame path by adding a compact side-by-side
      row for each named max frame, including total/mask/CCL/ROI time, ROI
      count, merged area, zero-quad area/time share, and quads.
      Completed. Reports now include `Per-Cause Max Frame Attribution`, using
      the same row shape as the worst-frame attribution table for each
      per-cause max-area and max-zero-quad-time frame. Local proof:
      `metrics/current/component_prefilter_per_cause_max_frame_attribution_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_per_cause_max_frame_attribution_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.78 ms avg / 3.37 ms P95 / 3.89 ms max,
      with 43 frames over 3 ms. The side-by-side table shows different ROI
      work classes: ROI-bound max-area frame 121 has 57,681 merged ROI pixels,
      1.13 ms ROI time, and 73.29% zero-quad time, while ROI-bound max
      zero-quad-time frame 9 has only 24,264 ROI pixels but 1.43 ms ROI time
      and 90.04% zero-quad time. Aggregate frame 124 is the opposite case:
      44,015 ROI pixels but only 19.25% zero-quad time. This supports keeping
      the next speed work split between broad no-candidate ROI scan/setup and
      large-area ROI scan cost, not treating all ROI tails as one shape.
- [x] Continue the per-cause attribution path by adding an explicit
      `ROI Tail Class` column, such as high-zero-quad, large-area, or mixed,
      derived only from diagnostic shares and never used for filtering.
      Completed. `Per-Cause Max Frame Attribution` now includes diagnostic-only
      ROI tail classes: `high_zero_quad`, `large_area`,
      `mixed_high_zero_quad_large_area`, and `mixed_or_moderate`. The class is
      rendered only in the report and is not used by filtering or pipeline
      control. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.79 ms avg / 3.30 ms P95 / 3.86 ms max,
      with 41 frames over 3 ms. The class split is now concrete: frame 121 is
      `large_area` with 57,681 merged ROI pixels and 73.43% zero-quad time;
      frame 3 is `mixed_high_zero_quad_large_area` with 51,782 ROI pixels and
      85.88% zero-quad time; frames 54, 30, and 38 are `high_zero_quad`; frame
      195 is `mixed_or_moderate`. This supports testing scratch/setup reuse
      and broad scan reduction before any run-list input experiment.
- [x] Continue the ROI-tail-class path by adding a small count summary of tail
      classes across all over-3ms frames, not just the per-cause max-frame
      representatives.
      Completed. `Over-3ms Zero-Quad ROI Summary` now includes an `ROI Tail
      Class` count table for all over-budget frames. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_summary_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_summary_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.80 ms avg / 3.38 ms P95 / 5.61 ms max,
      with 37 frames over 3 ms. The max was a mask outlier at 3.79 ms; CCL
      max stayed 1.71 ms. Across over-budget frames, tail classes were:
      12 `high_zero_quad`, 2 `large_area`, 3
      `mixed_high_zero_quad_large_area`, and 20 `mixed_or_moderate`. That means
      high-zero-quad and large-area ROI work matter, but the biggest bucket is
      broad distributed pressure; the next implementation pass should improve
      common ROI scan/setup cost without relying only on outlier classes.
- [x] Continue the ROI-tail-class summary path by adding class-by-cause counts,
      so `mixed_or_moderate` frames can be separated into mask, CCL, ROI, and
      aggregate pressure.
      Completed. The `ROI Tail Class` summary now includes a class-by-cause
      matrix for all over-3ms frames. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_by_cause_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_by_cause_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.81 ms avg / 3.29 ms P95 / 5.67 ms max,
      with 45 frames over 3 ms. The diagnostic max was a one-off outlier;
      max without the single slowest frame was 3.85 ms. Class-by-cause split:
      `high_zero_quad` = 2 mask / 5 CCL / 2 ROI / 3 mixed / 5 aggregate;
      `large_area` = 1 ROI / 3 aggregate; `mixed_high_zero_quad_large_area`
      = 2 ROI / 1 aggregate; `mixed_or_moderate` = 6 mask / 1 CCL / 4 ROI /
      10 aggregate. This confirms `mixed_or_moderate` is mostly distributed
      pressure, not a hidden ROI-only class.
- [x] Continue the class-by-cause path by adding per-class average stage times,
      so each class has mask/CCL/ROI cost shape beside its cause counts.
      Completed. The ROI tail-class summary now includes per-class average
      total, mask, CCL, and ROI timings. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_stage_averages_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_stage_averages_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.78 ms avg / 3.27 ms P95 / 3.98 ms max,
      with 40 frames over 3 ms. Per-class stage averages show different work
      shapes: `high_zero_quad` averaged 3.22 ms total with 895 us ROI;
      `large_area` averaged 3.23 ms with 1.00 ms ROI;
      `mixed_high_zero_quad_large_area` averaged 3.47 ms with 1.28 ms ROI;
      and `mixed_or_moderate` averaged 3.17 ms with 1.05 ms mask, 1.21 ms
      CCL, and 908 us ROI. This confirms the broad bucket is distributed,
      while the mixed high-zero-quad/large-area class is the clearest ROI-heavy
      implementation target.
- [x] Continue the per-class stage-average path by adding per-class P95 stage
      times, so stable class pressure can be separated from a few slow frames.
      Completed. The ROI tail-class section now includes P95 total, mask, CCL,
      and ROI times per class. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_stage_p95_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_stage_p95_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.83 ms avg / 3.41 ms P95 / 4.14 ms max,
      with 46 frames over 3 ms in the report run; max without the single
      slowest frame was 3.89 ms. Per-class P95s show the
      clearest ROI-heavy pressure in `mixed_high_zero_quad_large_area`:
      P95 ROI 1.73 ms and P95 CCL 1.79 ms. `high_zero_quad` had P95 ROI
      1.22 ms and P95 CCL 1.53 ms, while `mixed_or_moderate` still had
      distributed pressure: P95 mask 1.28 ms, CCL 1.38 ms, ROI 1.27 ms.
- [x] Continue the per-class P95 path by adding max stage times per class,
      making outlier class spikes visible without scanning worst-frame tables.
      Completed. The ROI tail-class section now includes max total, mask, CCL,
      and ROI times per class. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_stage_max_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_stage_max_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.80 ms avg / 3.31 ms P95 / 4.15 ms max,
      with 42 frames over 3 ms. The max table identified the worst isolated
      spike as `mixed_or_moderate` mask max 2.10 ms, while
      `mixed_high_zero_quad_large_area` remained the clearest ROI-heavy class
      with max ROI 1.66 ms. This reinforces a two-track speed plan: reduce
      mask outliers/common threshold cost and reduce ROI scan/setup cost for
      high-area/high-zero-quad classes.
- [x] Continue the per-class max path by adding the frame id for each class max
      stage, so max spikes can be debugged without manually scanning CSV rows.
      Completed. The ROI tail-class max-stage table now reports the frame id
      for max total, mask, CCL, and ROI per class. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_stage_max_frames_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_stage_max_frames_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.84 ms avg / 3.44 ms P95 / 7.37 ms max,
      with 37 frames over 3 ms. The max-frame ids exposed one large diagnostic
      outlier: `high_zero_quad` frame 0 had ROI 4.85 ms and total 7.37 ms,
      while the diagnostic max without the single slowest frame was 3.82 ms.
      Other useful max frames: `mixed_high_zero_quad_large_area` ROI max was
      frame 3 at 1.62 ms, `large_area` ROI max was frame 121 at 1.19 ms, and
      `mixed_or_moderate` mask max was frame 33 at 1.53 ms. This confirms
      class maxes need repeated-run stability before they drive implementation
      choices.
- [ ] Continue the class max-frame path by adding a repeated-run max-frame
      stability table for the class max rows, so one-off frame 0-style spikes
      can be separated from stable class tails.
- [x] Improve max-frame reporting generally by adding an outlier flag when one
      class max is far above that class P95 or when real max differs sharply
      from diagnostic max without the slowest frame.
      Completed the first general gate-level version. `Estimated Total Gate`
      now emits an outlier note when the real max is at least 500 us above the
      diagnostic max without the single slowest frame, while still treating the
      real max as the actual gate. Local proof:
      `metrics/current/component_prefilter_gate_outlier_note_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_gate_outlier_note_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. The
      CM5 report measured 2.78 ms avg / 3.26 ms P95 / 3.83 ms max, with
      37 frames over 3 ms and diagnostic max without the slowest frame
      3.67 ms, so the note correctly did not fire in that run. The
      prior frame-0 7.37 ms run would have been annotated by this rule.
- [ ] Continue the outlier-note path by adding a class-local outlier note when
      a class max stage is far above that class P95 stage.
- [ ] Improve outlier reporting generally by adding the slowest frame's
      stage breakdown directly under the outlier note when it fires.
- [ ] Improve class-stage reporting generally by adding a repeated-run summary
      for class maxes, since max values can be sensitive to CM5 scheduler
      noise.
- [x] Improve class-stage reporting generally by adding a compact "dominant
      P95 stage" column for each class to guide the next implementation pass.
      Completed. The per-class P95 table now includes `Dominant P95 Stage`,
      selected from mask, CCL, and ROI P95 values. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_dominant_p95_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_dominant_p95_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.79 ms avg / 3.30 ms P95 / 4.19 ms max,
      with 39 frames over 3 ms. Dominant P95 stages were ROI for
      `high_zero_quad` (ROI P95 2.12 ms) and
      `mixed_high_zero_quad_large_area` (ROI P95 1.65 ms), but CCL for
      `large_area` (CCL P95 1.33 ms) and `mixed_or_moderate`
      (CCL P95 1.35 ms). This gives a clearer implementation split: ROI work
      for high-zero-quad classes, CCL work for broad/moderate classes.
- [x] Continue the dominant-P95 path by adding a matching "dominant max stage"
      column, so P95 and max-stage recommendations can be compared directly.
      Completed. The per-class max table now includes `Dominant Max Stage`,
      selected from mask, CCL, and ROI max values. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_dominant_max_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_dominant_max_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.79 ms avg / 3.34 ms P95 / 6.74 ms max,
      with 34 frames over 3 ms and a single slowest-frame outlier at frame 27.
      Dominant max stages were CCL for `high_zero_quad`, `large_area`, and
      `mixed_or_moderate`, and ROI for `mixed_high_zero_quad_large_area`.
      This shifts the immediate max-tail read toward CCL hardening while still
      preserving ROI work for the mixed high-zero/large-area class.
- [x] Continue the dominant-max path by adding a mismatch summary for classes
      where dominant P95 stage and dominant max stage differ, so stable tails
      and one-off outliers are not treated as the same implementation target.
      Completed. The over-3ms ROI tail-class section now includes a compact
      mismatch table comparing `Dominant P95 Stage` against
      `Dominant Max Stage`. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_stage_mismatch_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_stage_mismatch_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches, but
      x86 had zero frames over 3 ms so the tail-class section did not render.
      CM5 measured 2.79 ms avg / 3.33 ms P95 / 3.92 ms max with 41 frames
      over 3 ms. All four classes had matching dominant P95 and max stages:
      CCL for `high_zero_quad`, `large_area`, and `mixed_or_moderate`, and ROI
      for `mixed_high_zero_quad_large_area`. That means the current target
      split is stable in this run, not only a max-frame artifact.
- [x] Continue the dominant-stage mismatch path by adding a report-visible
      "stable target" summary that lists only classes whose dominant P95 and
      max stages agree, so implementation passes can avoid outlier-only work.
      Completed. The over-3ms ROI tail-class section now includes a
      `Stable Dominant Stage` table that groups only classes whose dominant
      P95 and max stages agree. Local proof:
      `metrics/current/component_prefilter_roi_tail_stable_target_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_stable_target_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches, but
      x86 again had zero frames over 3 ms so the tail-class section did not
      render. The CM5 run was slower overall at 3.45 ms avg / 4.17 ms P95 /
      4.91 ms max with 173 frames over 3 ms, so treat it as a diagnostic
      class-shape run rather than a direct speed-regression proof. In that
      run, stable targets were `large_area` -> CCL and `high_zero_quad` plus
      `mixed_high_zero_quad_large_area` -> ROI. `mixed_or_moderate` mismatched
      CCL at P95 versus ROI at max, so broad/moderate frames need repeated-run
      validation before picking one implementation target.
- [ ] Continue the stable-target path by adding repeated-run agreement counts
      for each class/stage, so CM5 clock or scheduler variance cannot flip the
      target from one single diagnostic run.
- [ ] Improve stable-target reporting generally by adding the number of
      over-3ms frames represented by each stable stage bucket, so target
      priority accounts for affected frame count, not only class count.
- [ ] Improve dominant-stage reporting generally by avoiding duplicate P95/max
      recomputation inside the report renderer, keeping diagnostics cheap as
      more class tables are added.
- [ ] Improve class-stage reporting generally by adding a dominant-stage count
      summary across classes for both P95 and max, making the next subsystem
      target obvious without scanning both tables.
- [ ] Improve class-stage reporting generally by adding a one-line summary of
      how many classes are ROI-dominant, CCL-dominant, and mask-dominant.
- [ ] Improve stage-shape reporting generally by adding per-class average
      stage slack, making the needed reduction visible without recomputing it
      from targets.
- [ ] Improve class-by-cause reporting generally by adding a short
      "implementation implication" row per class, marked diagnostic-only, that
      maps observed cause distribution to allowed next work.
- [ ] Improve ROI-tail-class reporting generally by adding average stage times
      per class, making it clear whether each class is ROI-heavy or only
      over-budget because mask/CCL are also high.
- [x] Improve ROI-tail classification generally by making the class thresholds
      visible in the report header, so `high_zero_quad` and `large_area` are
      auditable instead of magic labels.
      Completed. The over-3ms zero-quad section now prints the thresholds used
      for ROI tail classes: `high_zero_quad` is zero-quad ROI time >= 75%, and
      `large_area` is merged ROI area >= 40,000 px. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_thresholds_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_thresholds_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was not materially changed by this report-only
      pass; the report measured 44 frames over 3 ms, 74.82% average zero-quad
      area share, and 70.20% average zero-quad time share among over-budget
      frames. The class labels are now auditable in every generated report.
- [x] Continue the threshold-visibility path by moving the ROI class threshold
      constants into named `const` values shared by classification and report
      text, avoiding duplicated literal thresholds.
      Completed. The benchmark now uses named constants for ROI tail class
      thresholds and renders the report text from the same values. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_threshold_consts_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_threshold_consts_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic report printed the shared thresholds as `high_zero_quad >=
      75.00%` and `large_area >= 40000 px`, with 38 frames over 3 ms in that
      run. This is a maintainability/reporting fix, not a speed change.
- [ ] Continue the threshold-constant path by moving ROI tail class labels into
      named constants or a tiny enum, so label strings cannot drift between
      counters, tables, and attribution rows.
- [ ] Improve heuristic reporting generally by adding a small unit test or
      golden-text check for ROI tail class labels and threshold text.
- [ ] Improve threshold reporting generally by adding threshold values to the
      CSV metadata or report header for any future heuristic report labels.
- [x] Improve ROI optimization planning generally by adding a small decision
      table that maps `ROI Tail Class` to allowed implementation work:
      scratch/setup reuse, row-scan reduction, or run-list/boundary input.
      Completed. The over-3ms ROI tail-class section now includes
      `Diagnostic Implementation Implication` rows for each class. Local proof:
      `metrics/current/component_prefilter_roi_tail_class_implications_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_roi_tail_class_implications_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      diagnostic estimated total was 2.80 ms avg / 3.37 ms P95 / 4.03 ms max,
      with 39 frames over 3 ms in the report run. The decision table maps
      `high_zero_quad` to no-candidate ROI scan/setup reduction, `large_area`
      to broad ROI row-scan and area-proportional work,
      `mixed_high_zero_quad_large_area` to reusable ROI scratch/setup plus row
      scan reduction before run-list input, and `mixed_or_moderate` to common
      mask/CCL/ROI overhead shaving. This keeps the next implementation work
      constrained to valid, non-dropping reductions.
- [ ] Continue the implication-table path by adding one concrete TODO link or
      task id per implication row, so report recommendations route directly to
      implementation tasks.
- [ ] Improve ROI planning generally by turning the implication table into a
      reusable helper so future ROI diagnostics can render the same decision
      rows without duplicating strings.
- [ ] Improve ROI outlier reporting generally by adding a CLI option to dump
      the ROI list for a named frame id, so max-frame investigations can be
      reproduced without scanning the full 200-frame report.
- [ ] Improve ROI-shape reporting generally by adding per-cause P95 merged ROI
      area and P95 zero-quad time share, so outlier maxima can be separated
      from stable tail pressure.
- [x] Improve ROI planning generally by adding a recommendation table that maps
      each cause shape to likely work: setup amortization, ROI scan reduction,
      or CCL scan reduction, explicitly marked as diagnostic guidance.
      Completed. The report now includes `Tail Shape | Diagnostic Guidance`
      under the over-3ms zero-quad summary when failed frames are present. Local
      proof:
      `metrics/current/component_prefilter_tail_work_guidance_x86_1280x800_200f.md`.
      CM5 report:
      `metrics/current/cm5/component_prefilter_tail_work_guidance_cm5_neon_1280x800_200f.md`.
      Result: local count comparison stayed clean with zero mismatches. CM5
      estimated total was 2.80 ms avg / 3.32 ms P95 / 3.98 ms max, with 39
      frames over 3 ms. Over-budget frames averaged 75.56% zero-quad ROI area
      and 70.96% zero-quad ROI time. The guidance table now explicitly maps
      ROI-bound high-zero-quad frames to ROI no-candidate scan/setup reduction,
      CCL-bound high-zero-quad frames to both CCL scan/root work and ROI
      no-candidate cost, and aggregate frames to broad common-overhead shaving.
- [ ] Continue the tail-guidance path by making the guidance conditional on
      measured shares, so low-zero-quad ROI-bound frames point to different ROI
      work than high-zero-quad ROI-bound frames.
- [ ] Improve diagnostic guidance generally by adding links from each guidance
      row to the exact TODO section that owns the recommended work.
- [ ] Improve tail-cause reporting generally by adding a cross-stage pressure
      note when CCL-bound frames also have high zero-quad ROI share, because
      those frames need both CCL scan reduction and ROI no-candidate reduction.
- [ ] Improve ROI summary reporting generally by adding a small repeated-run
      stability note for zero-quad shares, since shares are deterministic but
      timing-derived zero-quad time share can move with CM5 outliers.
- [ ] Improve worst-frame reporting generally by adding a report note when a
      frame is ROI-bound but zero-quad time share is low, flagging it as a
      different class of ROI work than no-candidate scanning.
- [ ] Improve ROI tail analysis generally by adding a zero-quad ROI-time
      percentile table for over-3ms frames only, separating common ROI waste
      from isolated outliers.
- [ ] Improve ROI diagnostics generally by turning the ROI-largest context into
      a small reusable row renderer, reducing future report drift between
      worst-frame, ROI-largest, and zero-quad tables.
- [ ] Improve ROI diagnostics generally by adding a compact "ROI waste score"
      column derived from zero-quad area share, zero-quad time share, and ROI
      count, clearly marked as a heuristic and not used for filtering.
- [ ] Improve ROI attribution generally by adding a compact per-frame ROI shape
      signature that combines ROI count, average area, max area, zero-quad
      share, and quads into one sortable diagnostic row.
- [x] Improve ROI generally by testing a merge/pad policy report that shows
      pre-merge ROI area versus post-merge ROI area without changing which ROIs
      are processed.
      Completed. CSV/reporting now track pre-merge ROI count/area/max area and
      merged ROI count/area/max area. Local proof report:
      `metrics/current/component_prefilter_roi_merge_area_x86_1280x800_200f.md`
      had zero count mismatches. The top local ROI frame, frame 3, had
      13 pre-merge ROIs and 13 merged ROIs with identical 51,782 total ROI
      pixels, so the local ROI tail is not caused by merge expansion.
- [x] Continue ROI analysis by adding per-ROI area listing for the worst ROI
      frame, capped to report output only, to identify whether one ROI or many
      medium ROIs dominate.
      Completed. Reports now include `Worst ROI Frame Area Breakdown` with the
      top 8 merged ROI areas and share of total merged ROI area. Local proof:
      `metrics/current/component_prefilter_worst_roi_area_breakdown_x86_1280x800_200f.md`
      had zero count mismatches against the saved baseline. Local worst ROI
      frame remained frame 3: ROI 625 us, 13 merged ROIs, 51,782 ROI pixels,
      largest ROI 16,368 px. CM5 report:
      `metrics/current/cm5/component_prefilter_worst_roi_area_breakdown_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total was 2.68 ms avg / 3.18 ms P95 / 3.70 ms
      max, with 24 frames over 3 ms. Worst ROI frame was also frame 3:
      ROI 1.46 ms, 13 merged ROIs, 51,782 ROI pixels. Top ROI areas were
      16,368 px (31.60%), 13,254 px (25.59%), then 3,690 px (7.12%).
      This means the ROI tail is mostly two large ROIs plus many medium/small
      ROIs, not one single pathological region.
- [x] Continue this ROI-area path by adding per-ROI contour timing for the
      worst ROI frame, gated behind diagnostics, so we can tell whether the two
      largest ROIs dominate time or whether repeated setup across many smaller
      ROIs is the real cost.
      Completed. Added `--roi-timing-diagnostics`, which records the top 8
      per-ROI contour timings only when explicitly enabled and marks the report
      as diagnostic. Local proof report:
      `metrics/current/component_prefilter_roi_timing_diagnostics_x86_1280x800_200f.md`
      had zero count mismatches. Local worst ROI frame 3: ROI 544 us; the top
      two ROIs were 155 us + 131 us, or 52.57% of ROI time, for 57.19% of ROI
      area. CM5 diagnostic report:
      `metrics/current/cm5/component_prefilter_roi_timing_diagnostics_cm5_neon_1280x800_200f.md`.
      Result: CM5 diagnostic estimated total was 2.72 ms avg / 3.23 ms P95 /
      3.80 ms max, with 27 frames over 3 ms. Worst ROI frame 3: ROI 1.41 ms;
      top two ROIs were 391 us + 338 us, or 51.66% of ROI time, for 57.19% of
      ROI area. This supports optimizing ROI contour cost by area bands and
      repeated per-ROI setup, not by assuming one single region dominates.
- [ ] Continue the per-ROI timing path by recording top ROI timings for the
      worst CCL and worst total frames too, so we can see whether ROI time is
      shape-stable across different tail causes.
- [ ] Improve ROI generally by adding a reusable ROI work iterator that returns
      `(roi, area, scratch)` in a stable order, making future sequential and
      rayon-friendly implementations share one setup path without adding rayon
      yet.
- [x] Improve ROI generally by adding an area-band ROI contour report
      (`small`, `medium`, `large`) that aggregates ROI count, total pixels,
      candidate quads, and time per band without changing accepted ROI
      coverage.
      Completed. `--roi-timing-diagnostics` now also reports `ROI Area Band
      Timing` with fixed area bands: small 0-4096 px, medium 4097-16384 px,
      and large 16385+ px. Local proof report:
      `metrics/current/component_prefilter_roi_area_bands_x86_1280x800_200f.md`
      had zero count mismatches. Local distribution: small 1357 ROIs /
      32.80 ms total / 24 us avg ROI; medium 134 ROIs / 5.83 ms / 43 us avg;
      large 8 ROIs / 1.22 ms / 153 us avg. CM5 diagnostic:
      `metrics/current/cm5/component_prefilter_roi_area_bands_cm5_neon_1280x800_200f.md`.
      Result: small 1357 ROIs / 88.37 ms total / 65 us avg ROI; medium
      134 ROIs / 15.88 ms / 118 us avg; large 8 ROIs / 3.24 ms / 404 us avg.
      Small ROIs dominate total ROI time by count, while larger ROIs are
      cheaper per pixel. This points at fixed per-ROI setup and empty-row scan
      overhead as real targets.
- [x] Continue the area-band path by adding ROI empty-row/non-empty-row counts
      per band, gated behind diagnostics, to prove whether small-ROI time is
      setup overhead or real foreground/border scan work.
      Completed. ROI timing diagnostics now count empty and non-empty rows per
      top ROI and area band. Local proof:
      `metrics/current/component_prefilter_roi_row_activity_x86_1280x800_200f.md`
      had zero count mismatches. Local result: small-band rows were 97.54%
      non-empty, medium 98.36%, large 97.92%. CM5 report:
      `metrics/current/cm5/component_prefilter_roi_row_activity_cm5_neon_1280x800_200f.md`.
      Result: the same row activity held on device: small 1,474 empty /
      58,560 non-empty rows, medium 166 / 9,976, large 18 / 849. Empty-row
      skipping is therefore not a high-upside path for this video; ROI contour
      work is scanning mostly active rows, and the count of small ROI calls is
      the bigger pressure.
- [x] Continue the row-activity path by measuring foreground pixel density per
      ROI area band, gated behind diagnostics, to distinguish dense active rows
      from sparse rows that still force scalar scanning.
      Completed. ROI timing diagnostics now include foreground pixel counts and
      density for top ROIs and each area band. Local proof:
      `metrics/current/component_prefilter_roi_density_x86_1280x800_200f.md`
      had zero count mismatches. Local density was stable across bands:
      small 27.96%, medium 28.14%, large 26.14%. CM5 report:
      `metrics/current/cm5/component_prefilter_roi_density_cm5_neon_1280x800_200f.md`.
      Result: same density on device, with CM5 ROI contour timing at
      556.43 us avg / 942.04 us P95 / 1.45 ms max. Because rows are mostly
      non-empty but only about 26-28% foreground, a run-list-backed ROI contour
      input is a plausible next algorithmic speed path; pure empty-row skipping
      is not.
- [x] Continue the density path by measuring how many CCL runs intersect each
      ROI area band, so a run-list-backed ROI contour prototype has an expected
      work count before implementation.
      Completed using a diagnostic-only foreground-run counter inside each ROI.
      This does not expose or change the production CCL run buffers yet; it
      estimates the same work shape from the mask. Local proof:
      `metrics/current/component_prefilter_roi_run_work_x86_1280x800_200f.md`
      had zero count mismatches. Local run workload over 200 frames:
      small 177,896 runs / 131.09 runs per ROI, medium 44,225 / 330.03, large
      11,575 / 1446.87. CM5 report:
      `metrics/current/cm5/component_prefilter_roi_run_work_cm5_neon_1280x800_200f.md`.
      Result: same counts on device, with ROI contour timing at 591.29 us avg /
      987.98 us P95 / 1.54 ms max. A run-list path would replace about
      4.02M ROI pixels with about 233.7k run records across the fixture, but
      those runs are fragmented enough that the prototype must avoid heavy
      per-run overhead.
- [x] Continue the run-work path by estimating boundary-transition count per ROI
      band, because contour extraction needs borders, not all foreground runs.
      Completed with a diagnostic-only exposed-edge estimate for each ROI and
      area band. Local proof:
      `metrics/current/component_prefilter_roi_boundary_work_x86_1280x800_200f.md`
      had zero count mismatches. Local boundary workload over 200 frames:
      small 764,010 edges / 563.01 edges per ROI, medium 179,078 /
      1336.40, large 54,462 / 6807.75. CM5 report:
      `metrics/current/cm5/component_prefilter_roi_boundary_work_cm5_neon_1280x800_200f.md`.
      Result: same edge counts on device, with ROI contour timing at
      610.78 us avg / 1.01 ms P95 / 1.61 ms max in the diagnostic run. The
      contour-relevant work estimate is about 998k boundary edges versus
      4.02M ROI pixels, so a run/boundary-backed path has possible upside, but
      the representation must be cheap and mostly allocation-free.
- [x] Continue the boundary-work path by checking whether the existing
      candidate quads correlate better with boundary edges, foreground runs, or
      ROI area; use this to decide whether to prototype run-list contours or
      optimize the current scanner first.
      Completed with a diagnostic-only Pearson correlation table against
      candidate quads per ROI. Local proof:
      `metrics/current/component_prefilter_roi_quad_correlation_x86_1280x800_200f.md`
      had zero count mismatches. Local correlations were weak: ROI area 0.0690,
      foreground runs 0.1127, boundary edges 0.0508, ROI time -0.3076. CM5
      report:
      `metrics/current/cm5/component_prefilter_roi_quad_correlation_cm5_neon_1280x800_200f.md`.
      Result: deterministic work-shape correlations matched on device: ROI
      area 0.0690, foreground runs 0.1127, boundary edges 0.0508. ROI-time
      correlation was diagnostic-noisy and not used as a production gate. This
      says candidate yield is not well predicted by any single work-shape
      signal, so speed work should reduce broad ROI scan/setup cost rather than
      prioritize only high-yield-looking ROIs.
- [x] Continue the correlation path by adding a zero-quad versus nonzero-quad
      ROI split per area band, so we can see how much ROI time is spent on
      regions that never produce candidates without dropping them.
      Completed with diagnostic-only zero-quad/nonzero-quad counters and time
      totals in the ROI area-band table. Local proof:
      `metrics/current/component_prefilter_roi_zero_quad_split_x86_1280x800_200f.md`
      had zero count mismatches. x86 result: zero-quad ROIs were 990/1357
      small, 62/134 medium, and 6/8 large; zero-quad time was 27.72 ms,
      3.92 ms, and 876 us respectively. CM5 report:
      `metrics/current/cm5/component_prefilter_roi_zero_quad_split_cm5_neon_1280x800_200f.md`.
      Result: same zero/nonzero split on device. CM5 zero-quad ROI time was
      72.28 ms small, 10.16 ms medium, and 2.35 ms large, versus nonzero
      time of 16.08 ms, 5.83 ms, and 944 us. Across all bands, zero-quad
      ROIs consumed about 84.79 ms of 107.65 ms ROI contour time, so most ROI
      cost is broad scan/setup work that produces no candidates. Estimated
      total in this diagnostic run was 2.81 ms avg / 3.34 ms P95 / 3.85 ms max,
      with ROI contour at 628.47 us avg / 1.02 ms P95 / 1.60 ms max.
- [x] Continue the zero-quad split path by adding zero-quad time share and
      cumulative top zero-quad ROI time share to the report, so broad ROI
      scan/setup savings can be sized without dropping valid regions.
      Completed with zero-quad ROI share/time-share columns in the area-band
      table plus a `Top Zero-Quad ROI Timing` table. Local proof:
      `metrics/current/component_prefilter_roi_zero_quad_share_x86_1280x800_200f.md`
      had zero count mismatches. CM5 report:
      `metrics/current/cm5/component_prefilter_roi_zero_quad_share_cm5_neon_1280x800_200f.md`.
      Result: CM5 zero-quad ROIs consumed 81.59% of small-band ROI time,
      63.12% of medium-band ROI time, and 71.26% of large-band ROI time.
      The largest individual zero-quad ROI was 493 us, but the top 8 zero-quad
      ROIs were only 3.83% of total zero-quad time, so the cost is diffuse.
      This argues against trying to special-case a few pathological ROIs and
      toward reducing common scan/setup cost across all no-candidate regions.
      CM5 estimated total in this run was 2.84 ms avg / 3.36 ms P95 / 9.06 ms
      max; the max was a mask timing outlier, while CCL stayed at 1.70 ms max
      and ROI at 1.64 ms max.
- [x] Continue the zero-quad share path by adding a per-frame zero-quad ROI
      count/time table sorted by ROI time, so we can see whether high-total
      frames are driven by many small zero-quad regions or a few larger ones.
      Completed with `Top Frames By Zero-Quad ROI Time`, backed by per-frame
      zero-quad ROI count, time, and area totals. Local proof:
      `metrics/current/component_prefilter_zero_quad_frames_x86_1280x800_200f.md`
      had zero count mismatches. CM5 report:
      `metrics/current/cm5/component_prefilter_zero_quad_frames_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total was 2.78 ms avg / 3.33 ms P95 / 4.13 ms max,
      with ROI at 626.92 us avg / 1.06 ms P95 / 1.88 ms max. The top
      zero-quad frame was frame 3: total 3.68 ms, ROI 1.60 ms, zero-quad
      time 1.37 ms, 11 zero-quad ROIs, and 50,019 zero-quad ROI pixels
      covering 96.59% of merged ROI area. Across the top 12 zero-quad frames,
      zero-quad work was typically 73-86% of ROI time and 74-100% of merged
      ROI area. This confirms the ROI tail is not a detection-count problem;
      it is repeated scanning of no-candidate regions that still must be
      processed correctly.
- [x] Continue the per-frame zero-quad path by adding a zero-quad ROI size
      histogram for the worst zero-quad frames, so we know whether scratch
      reuse should target many small ROIs or large-area no-candidate scans.
      Completed with `Worst Zero-Quad Frame ROI Size Mix`, using the same
      small/medium/large area bands as the ROI band table. Local proof:
      `metrics/current/component_prefilter_zero_quad_size_mix_x86_1280x800_200f.md`
      had zero count mismatches. CM5 report:
      `metrics/current/cm5/component_prefilter_zero_quad_size_mix_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total was 2.77 ms avg / 3.31 ms P95 / 4.38 ms max,
      with ROI at 628.41 us avg / 1.09 ms P95 / 2.06 ms max. The worst
      zero-quad frames are dominated by small ROIs by count: frame 3 had
      9 small and 2 medium zero-quad ROIs, frame 38 had 11 small, frame 199
      had 9 small and 1 medium, and frame 27 had 12 small. A few frames have
      one large zero-quad ROI, but the common pattern is many small no-candidate
      ROIs, so reusable setup/scratch reduction should come before large-ROI
      specialization.
- [x] Continue the zero-quad size path by adding per-frame average zero-quad
      ROI setup cost estimates grouped by ROI count, so we can size the benefit
      of reusable scratch before touching contour semantics.
      Completed with `Zero-Quad ROI Count Cost`, grouping frames by zero-quad
      ROI count and reporting total time, average frame time, average ROI time,
      and max frame time. Local proof:
      `metrics/current/component_prefilter_zero_quad_roi_count_cost_x86_1280x800_200f.md`
      had zero count mismatches. CM5 report:
      `metrics/current/cm5/component_prefilter_zero_quad_roi_count_cost_cm5_neon_1280x800_200f.md`.
      Result: the CM5 run was globally slower than adjacent runs
      (3.25 ms avg total, ROI 930.43 us avg), so absolute timing should be
      treated as noisy. The shape is still actionable: frames with 1-3
      zero-quad ROIs averaged 336 us zero-quad time and 131 us per zero-quad
      ROI; 4-7 averaged 672 us and 125 us/ROI; 8-11 averaged 1.09 ms and
      122 us/ROI; the single 12+ frame averaged 1.32 ms and 110 us/ROI. This
      supports a reusable contour worker/scratch pass because repeated per-ROI
      overhead appears to scale with zero-quad ROI count.
- [x] Continue the ROI-count setup path by adding a repeated-run diagnostic for
      this exact report so the per-zero-quad-ROI cost estimate can be separated
      from CM5 load/timer noise before implementation decisions.
      Completed with three repeated CM5 runs using the same binary and config.
      Summary report:
      `metrics/current/cm5/component_prefilter_zero_quad_roi_count_cost_repeats_cm5_neon_1280x800_200f.md`.
      Raw run reports:
      `metrics/current/cm5/component_prefilter_zero_quad_roi_count_cost_repeat1_cm5_neon_1280x800_200f.md`,
      `metrics/current/cm5/component_prefilter_zero_quad_roi_count_cost_repeat2_cm5_neon_1280x800_200f.md`,
      and
      `metrics/current/cm5/component_prefilter_zero_quad_roi_count_cost_repeat3_cm5_neon_1280x800_200f.md`.
      Result: stable total average was 2.79 ms across all three runs, with ROI
      average at 622.68 us, 624.44 us, and 641.99 us. Common zero-quad ROI
      buckets measured about 76-83 us per zero-quad ROI in runs 1-2, and run 3
      only diverged in the 8-11 bucket because of an isolated max spike. The
      noisy prior 3.25 ms total run was not stable, but repeated-call ROI
      pressure is stable enough to justify direct setup/reset instrumentation.
- [ ] Continue the repeated-run path by adding a small local script or bench
      mode that emits a compact repeated-run summary automatically, avoiding
      manual extraction when CM5 timing noise appears.
- [ ] Improve ROI generally by using the repeated-run baseline as the acceptance
      gate for ROI scratch/setup changes: counts must match, avg ROI must drop,
      and P95/max must not regress across at least three CM5 runs.
- [x] Improve ROI generally by instrumenting contour setup/reset as its own
      substage inside the ROI candidate finder, gated behind diagnostics, so
      reusable scratch work has a direct target instead of an inferred one.
      Completed by adding `apply_roi_quads_into_with_report` to
      `CandidateQuadFinder` and using it only when
      `--roi-timing-diagnostics` is enabled. This keeps the normal
      fast-no-report path unchanged while exposing contour detailed stage
      timings for zero-quad ROIs. Local proof:
      `metrics/current/component_prefilter_zero_quad_contour_substages_x86_1280x800_200f.md`
      had zero count mismatches. CM5 report:
      `metrics/current/cm5/component_prefilter_zero_quad_contour_substages_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total was 2.77 ms avg / 3.31 ms P95 / 4.20 ms max,
      with ROI at 625.28 us avg / 1.05 ms P95 / 1.61 ms max. Zero-quad
      contour substages totaled 42.44 ms background, 35.07 ms raster follow,
      3.17 ms quad filter, and 0 label setup across the 200-frame run. This
      says the main zero-quad ROI cost is background marking plus raster scan,
      not quad filtering or label setup.
- [x] Continue the contour-substage path by splitting external-only background
      marking into clear/setup and scan/fill timing, so we know whether to
      optimize mark-plane clearing or background traversal first.
      Completed by recording contour detailed stage IDs for background mark
      clearing and background scan/fill separately. Local proof:
      `metrics/current/component_prefilter_zero_quad_background_split_x86_1280x800_200f.md`
      had zero count mismatches. CM5 report:
      `metrics/current/cm5/component_prefilter_zero_quad_background_split_cm5_neon_1280x800_200f.md`.
      Result: CM5 estimated total was 2.77 ms avg / 3.25 ms P95 / 3.90 ms max,
      with ROI at 629.70 us avg / 1.05 ms P95 / 1.61 ms max. Zero-quad
      background was 42.48 ms total; background clear was only 2 us total,
      while background scan/fill was 42.12 ms. Therefore mark-plane clearing is
      not worth chasing. The real target is avoiding or reducing the
      frame-connected background traversal for external-only ROI candidate
      extraction.
- [x] Continue the background-scan path by adding a foreground-start-only
      external contour prototype for ROI candidate extraction, preserving
      current quads and comparing against Suzuki external on the same ROIs.
      Rejected and reverted. The local x86 report showed the expected speed
      direction, with ROI contour time at 188.43 us avg versus the Suzuki
      external baseline around 210-300 us, but it failed the count gate:
      128 count mismatches, first mismatch at frame 5 where baseline
      `roi_quads=2` and the foreground-only prototype emitted `roi_quads=3`.
      The issue is semantic, not just performance: without frame-connected
      background marking, enclosed internal regions can look like valid
      external starts and produce extra ordered quads. Report:
      `metrics/current/component_prefilter_foreground_external_x86_1280x800_200f.md`.
- [ ] Continue the foreground-start rejection path by adding a debug comparison
      dump for the first mismatch frame/ROI, showing Suzuki accepted starts,
      foreground-only starts, and the extra quad geometry before any new
      replacement is attempted.
- [ ] Improve external-only ROI contour generally by testing a hybrid
      background-mark mode that only proves background connectivity around
      ambiguous foreground starts, preserving current quads before any speed
      timing is trusted.
- [x] Improve contour generally by adding a documented stage-ID map for contour
      detailed metrics, so future report consumers do not rely on implicit
      numeric stage IDs.
      Completed. The contour implementation now uses named stage constants for
      the detailed contour metrics, and the component-prefilter report prints
      the map directly in `Zero-Quad Contour Substages`.
      Local proof:
      `metrics/current/component_prefilter_contour_stage_id_map_x86_1280x800_200f.md`.
      Result: count comparison stayed clean with zero mismatches; estimated
      total was 900.88 us avg / 1.12 ms P95 / 1.41 ms max on this noisy local
      diagnostic run. This is a maintainability/reporting change, not a speed
      change.
- [ ] Continue the contour stage-ID path by exporting a small helper that
      converts detailed contour stage IDs to names, so every report can render
      stage names without duplicating a manual map.
- [ ] Improve contour diagnostics generally by adding per-algorithm stage
      coverage tests: Suzuki external should emit background/raster stages,
      CCOMP should emit label/raster stages, and non-detailed metrics should
      emit no per-stage timings.
- [ ] Improve ROI generally by investigating an external-only contour mode that
      avoids full ROI background marking when the candidate finder only needs
      foreground external borders, preserving current quads before replacing
      the existing path.
- [ ] Improve ROI generally by adding a reusable ROI contour worker object that
      owns temporary row/visited buffers and can process repeated ROIs without
      reallocating or rebuilding per-call state.
- [ ] Improve ROI generally by adding a no-output fast accounting path inside
      ROI contour diagnostics that measures setup/reset overhead separately
      from row scan time, then optimize whichever dominates.
- [ ] Improve ROI generally by reusing per-ROI contour scratch and row-state
      buffers across all ROIs, then prove the zero-quad time share drops
      without changing candidate counts.
- [ ] Improve ROI generally by adding a non-dropping contour prepass/scratch
      path that can identify no-candidate ROIs while preserving current output,
      then compare its scan/setup cost against full Suzuki on the same ROIs.
- [ ] Improve ROI generally by adding a broad scan/setup cost model that
      estimates savings from per-ROI setup reuse, run-list input, and boundary
      input using the same diagnostic ROI samples.
- [ ] Improve ROI generally by adding a `ContourInput` abstraction that can
      accept either mask rows or precomputed run/boundary rows, while preserving
      current Suzuki output for the mask-row backend.
- [ ] Improve ROI generally by designing the run-list contour adapter around
      borrowed contiguous run slices per row/ROI, avoiding allocation per ROI
      and keeping it rayon-friendly without enabling rayon.
- [ ] Improve ROI generally by prototyping a run-list-to-border-candidate
      adapter that preserves current Suzuki ROI results, then compare run-count
      work against pixel-area work without changing detections.
- [ ] Improve ROI generally by testing a run-list-backed ROI contour input that
      consumes CCL run ranges for each ROI instead of rescanning the binary mask
      rows from scratch.
- [ ] Improve ROI generally by moving per-ROI Suzuki setup into a reusable
      scratch object that can be reset per ROI without reallocating or rebuilding
      repeated row metadata.
- [x] Improve ROI generally by measuring quad extraction time per ROI area band,
      so ROI contour work can be reduced without changing candidate coverage.
      Covered by the diagnostic area-band report above. It measures aggregate
      ROI contour time per area band while preserving all ROI coverage.
- [ ] Continue worst-frame side-by-side work by adding a delta-to-target column
      for total, mask, CCL, and ROI in the attribution table.
- [ ] Improve reporting generally by adding a compact "stage owner" label for
      each over-3ms frame: mask, CCL, ROI, or mixed.
- [ ] Improve report usability generally by adding a one-line "next likely
      target" inference from tail cause plus overlap mix, clearly marked as
      heuristic.
- [ ] Improve CCL generally by using the overlap-class data to test a
      single-overlap-focused optimization before any more multi-overlap work.
- [ ] Improve CCL generally by adding a low-overhead histogram for overlap
      class by worst frame, gated behind diagnostics, so cold-path assumptions
      are measured before restructuring.
- [ ] Improve CCL codegen generally by adding a scripted assembly-summary
      helper that reports symbol presence, instruction-looking line counts, and
      call counts for hot CCL functions after release builds.
- [x] Improve CCL generally by adding a "rejected micro-optimization" note near
      the duplicated overlap loops so future passes do not re-test helper
      extraction or forced inlining without new evidence.
      Kept. Added a short code note above the compact overlap scanners stating
      that helper extraction and forced inlining were both measured slower on
      the component-prefilter fixture. This was validated with the normal x86
      component-prefilter build; no CM5 timing was needed because this is a
      comment-only guardrail.
- [x] Continue the rejected-micro-optimization guardrail by linking each note
      to the exact committed report filenames in nearby developer docs rather
      than expanding hot-path comments.
      Completed in `metrics/current/rejections.md`. The hot-path comment stays
      short, while the report index links the helper-extraction and
      forced-inline rejections to exact x86 and CM5 report filenames.
- [ ] Continue the rejection-index path by adding entries for rejected mask prep
      experiments, starting with the polarity-specialized NEON threshold/write
      variant.
- [ ] Improve rejection tracking generally by adding a required "kept baseline"
      field to future report notes so every rejected optimization has an
      apples-to-apples reference.
- [x] Improve performance-process hygiene generally by adding a small
      `metrics/current/rejections.md` index of rejected CCL micro-optimizations
      and their measured numbers.
      Completed. The index records the compact overlap helper extraction and
      forced inline assignment experiments, including baseline reports,
      rejected reports, fixture, status, and measured deltas.
- [ ] Continue the rejections index by adding a quick grep-able tag convention
      such as `Status: rejected and reverted` for every future rejected report.
- [ ] Improve performance-process hygiene generally by adding a TODO checklist
      template for future experiments: hypothesis, exact command, baseline
      report, variant report, count equality, CM5 result, keep/revert decision.
- [x] Improve CCL maintainability generally by documenting why the duplicated
      four/eight overlap loops are intentionally kept inline for speed.
      Completed with the same hot-path note. The duplicated four/eight loops
      remain inline because the measured helper abstraction regressed x86 CCL
      from 397.75 us to 404.21 us and forced inlining regressed CM5 CCL from
      1.14 ms to 1.17 ms.
- [x] Continue CCL maintainability by adding a short test/report reference near
      the TODO entry for the duplicated loop decision, so the code comment can
      stay terse.
      Completed through the CCL rejection index entry and the completed TODO
      notes above. The duplicated loop decision now points to
      `metrics/current/rejections.md`, which contains exact report filenames
      and measured deltas.
- [ ] Continue CCL maintainability by adding a compact comment above the TODO
      section explaining that rejected entries should move into the rejections
      index after commit.
- [ ] Improve maintainability generally by adding a small docs section that
      explains when a hot-path comment should stay terse and when details
      belong in benchmark reports.
- [ ] Improve maintainability generally by collecting repeated CCL benchmark
      commands into a script or documented command block without changing the
      benchmark workload.
- [x] Improve CCL generally by adding a worst-frame counter comparison helper
      that verifies a candidate scan-loop optimization keeps component,
      prefilter, ROI, quad, and detection counts identical before CM5 timing is
      trusted.
      Completed. `video_aruco_component_prefilter` now accepts
      `--count-baseline-csv` and renders a count-equality section comparing
      per-frame components, prefiltered components, merged ROIs, merged ROI
      area, ROI quads, and detections. Local proof report:
      `metrics/current/component_prefilter_count_compare_x86_1280x800_200f.md`.
      Result: zero mismatches against
      `metrics/current/component_prefilter_ccl_direct_index_overlap_x86_1280x800_200f.csv`;
      current local timing was 868.35 us avg / 1.06 ms P95 / 1.38 ms max.
- [x] Continue the count-comparison path by adding optional nonzero exit status
      for mismatches, so CI or shell scripts can fail before CM5 deployment.
      Completed. `--fail-on-count-mismatch` now returns an error when
      `--count-baseline-csv` detects any count mismatch. Passing proof report:
      `metrics/current/component_prefilter_count_compare_failflag_x86_1280x800_200f.md`
      had zero mismatches and exit 0. Intentional mismatch proof used
      `--max-frames 199` against a 200-frame baseline and exited 1 with
      `frame_count` mismatch 200 vs 199.
- [x] Continue the fail-fast count path by making the benchmark print the
      first mismatch field to stderr before returning the nonzero status.
      Completed. The failing path now prints the first mismatch as
      `count mismatch: frame=... field=... baseline=... current=...` before
      returning the existing error. Intentional mismatch proof used
      `--max-frames 199` and reported `frame_count` 200 vs 199.
- [x] Continue the fail-fast path by adding a report-only summary row for the
      first mismatch so users can see it without opening the detailed table.
      Completed. Count-comparison reports now include a `first_mismatch`
      summary line before the mismatch table. Proof report:
      `metrics/current/component_prefilter_count_compare_first_mismatch_x86_199f.md`
      showed `first_mismatch: frame=199 field=frame_count baseline=200 current=199`.
- [ ] Continue the count-report path by adding the first mismatch to the
      zero/nonzero pass-fail summary near the top of the report as well.
- [ ] Improve report readability generally by adding a compact "validation"
      table that groups count equality, diagnostic feature status, and target
      gate status in one place.
- [ ] Improve validation generally by allowing count comparison against another
      report markdown file as well as CSV, so archived report-only baselines can
      still be used.
- [ ] Improve validation generally by adding a lightweight count-only mode that
      skips report tables when a script only needs pass/fail equality.
- [ ] Improve measurement generally by adding a small wrapper command that runs
      baseline + variant + count comparison with fixed arguments and produces a
      single report bundle.
- [ ] Improve CCL generally by evaluating a deferred-stat update mode: store
      run label/geometry during scan and accumulate component stats in one
      compact pass afterward, then compare against the current online-stat path
      for frame 38 and the full 200-frame fixture.
- [ ] Add early tiny-component accounting where correctness allows: reject
      components that can no longer reach `min_width`, `min_height`, or
      `min_area` before they pay the full general component bookkeeping cost.
      This must not drop any component that could later satisfy the configured
      filter.
- [ ] Reduce CCL tail on frame 38. Target: CCL max below 1.35 ms on CM5 while
      preserving accepted component counts and detections.
- [x] NEON-optimize box-local high-pass mask prep: reduce column-update and
      threshold-row cost, remove avoidable divides/branches, and keep output
      byte-identical to the current mask.
      First pass simplified the NEON radius-3 threshold/write kernel for the
      binary-inverted mask path. It now writes the compare mask directly for
      binary output or bit-inverts it for binary-inverted output, avoiding the
      previous vector select between constant 0/255 vectors. The x86 control
      fixture matched output counts exactly.
      x86 control result:
      `metrics/current/component_prefilter_neon_mask_write_x86_control_1280x800_200f.md`.
      CM5 result:
      `metrics/current/cm5/component_prefilter_neon_mask_write_cm5_neon_1280x800_200f.md`.
      Compared with the prior CM5 tail-cause run, mask prep moved from
      1.01 ms avg / 1.27 ms P95 / 1.59 ms max to 969.40 us avg /
      1.04 ms P95 / 1.35 ms max. Estimated total moved from 2.74 ms avg /
      3.31 ms P95 / 4.31 ms max / 32 frames over 3 ms to 2.70 ms avg /
      3.19 ms P95 / 7.37 ms max / 24 frames over 3 ms. The 7.37 ms max was a
      CCL outlier on frame 33, not a mask regression.
- [x] Test and reject a polarity-specialized NEON threshold/write entry point
      for the common binary-inverted radius-3 mode.
      The experiment moved the polarity decision outside the SIMD chunk loop,
      but it regressed CM5 behavior and was reverted. Output counts matched on
      the x86 control fixture, so this appears to be codegen/inlining or
      instruction scheduling rather than correctness.
      x86 control result:
      `metrics/current/component_prefilter_neon_polarity_specialized_x86_control_1280x800_200f.md`.
      CM5 rejected result:
      `metrics/current/cm5/component_prefilter_neon_polarity_specialized_cm5_neon_1280x800_200f.md`.
      Compared with the kept NEON mask-write report, mask prep regressed from
      969.40 us avg / 1.04 ms P95 to 1.14 ms avg / 1.20 ms P95, and frames
      over 3 ms regressed from 24 to 67. Do not reapply this shape without
      inspecting generated AArch64 assembly first.
- [ ] Continue the NEON threshold/write path by inspecting generated AArch64
      assembly for the kept direct-mask writer versus the rejected
      polarity-specialized writer, then only retry if the assembly points to a
      concrete fix.
- [ ] Improve mask prep generally by adding a tiny standalone threshold-row
      microbench for native gray radius-3 binary-inverted rows, so NEON codegen
      experiments can be tested without full pipeline noise.
- [ ] Improve mask prep generally by investigating whether the edge columns and
      top/bottom rows can share a small precomputed edge-count table per frame
      size, reducing scalar edge arithmetic without changing output.
- [x] Split adaptive-threshold substage timing behind an explicit diagnostic
      feature so normal `metrics` builds do not pay per-row `Instant::now()`
      overhead inside mask prep.
      Added `eidos-mask/threshold-substage-timing`; normal x86/neon metrics
      builds now report only the outer mask stage timing, while column/update/
      threshold-row counters stay zero unless the diagnostic feature is enabled.
      x86 strict result:
      `metrics/current/component_prefilter_threshold_metrics_split_x86_1280x800_200f.md`.
      Estimated total averaged 957.96 us, P95 1.15 ms, max 1.53 ms, with
      zero frames above 3 ms. Mask prep averaged 262.26 us and maxed at
      665.86 us.
      CM5 strict result:
      `metrics/current/cm5/component_prefilter_threshold_metrics_split_cm5_neon_1280x800_200f.md`.
      Estimated total moved from the previous gate-count run's 2.96 ms avg /
      5.22 ms max / 85 frames over 3 ms to 2.83 ms avg / 4.28 ms max /
      51 frames over 3 ms. Mask prep moved from 1.14 ms avg to 994.05 us avg.
      This was measurement overhead removal, not a mask algorithm win; the
      real max is still too high.
- [x] Run an explicit `threshold-substage-timing` CM5 diagnostic pass only when
      needed to split mask outliers into column initialization, column update,
      and threshold-row costs without contaminating the normal 3 ms gate.
      Added feature forwarding in `eidos-benches` so
      `threshold-substage-timing` can be enabled explicitly for diagnostics.
      CM5 diagnostic result:
      `metrics/current/cm5/component_prefilter_threshold_substage_diag_cm5_neon_1280x800_200f.md`.
      This run is not a production gate because it intentionally enables
      per-row timing. It showed mask prep at 1.11 ms avg, with column init
      negligible at 1.57 us avg, column update at 250.30 us avg, and threshold
      row/write at 767.39 us avg. That confirmed the threshold/write row is the
      main mask target.
- [ ] Continue threshold diagnostics by adding an optional row-percentile dump
      for the slowest mask frame only, so one bad frame can be inspected
      without timing every row in every frame.
- [ ] Improve mask diagnostics generally by adding a byte-for-byte mask compare
      helper for x86-vs-CM5 fixture dumps, so NEON mask changes can be proven
      against the local scalar/x86 output as well as counts.
- [x] Improve benchmark reporting generally by recording active diagnostic
      timing features in every report, so stage numbers cannot be confused
      with production-equivalent timings.
      Added a `Diagnostic Feature` table to
      `video_aruco_component_prefilter` reports. It records
      `ccl-substage-timing` and `threshold-substage-timing` as true/false at
      compile time, which made the CM5 threshold diagnostic visibly distinct
      from the normal gate reports.
- [x] Add a production-comparable benchmark guard so diagnostic timing builds
      and runtime diagnostic flags cannot accidentally be used as hard timing
      gates.
      Added `--require-production-comparable` to
      `video_aruco_component_prefilter`. The binary now fails before timing if
      `ccl-substage-timing`, `ccl-root-hit-diagnostics`,
      `threshold-substage-timing`, or `--roi-timing-diagnostics` are active.
      Reports also now show `require-production-comparable` and
      `production-comparable` rows. Local proof:
      `metrics/current/component_prefilter_production_guard_x86_1280x800_200f.md`.
      CM5 proof:
      `metrics/current/cm5/component_prefilter_production_guard_cm5_neon_1280x800_200f.md`.
      Result: the intentional local diagnostic run failed with the guard set.
      The guarded x86 production-comparable run measured 893.85 us avg /
      1.11 ms P95 / 1.45 ms max, and the guarded CM5 NEON run measured
      2.68 ms avg / 3.15 ms P95 / 3.69 ms max. This confirms the recent
      upward timing jumps came from diagnostic/reporting paths or rejected
      experiments, not from the kept production-comparable path.
- [ ] Continue the production-guard path by wiring the same
      `--require-production-comparable` behavior into the other video/stage
      benchmark binaries, so every hard-gate report can fail fast when
      diagnostic features contaminate timing.
- [ ] Improve benchmark hygiene generally by adding a single bench-run
      manifest beside each report that records command line, git commit,
      target triple, enabled Cargo features, rustc version, and CM5 clock/
      governor/temperature context.
- [x] Continue diagnostic feature reporting by adding the active acceleration
      feature set (`x86`, `neon`, `simd`, `rayon`) beside diagnostic timers in
      the same table.
      Added an `Acceleration Feature` table to
      `video_aruco_component_prefilter` reports. This makes x86-vs-CM5
      comparisons explicit without relying on file names or command history.
      Local proof:
      `metrics/current/component_prefilter_accel_features_x86_1280x800_200f.md`.
      CM5 proof:
      `metrics/current/cm5/component_prefilter_accel_features_cm5_neon_1280x800_200f.md`.
      Result: the guarded x86 run recorded `x86=true`, `neon=false`,
      `simd=false`, `rayon=false` and measured 931.77 us avg / 1.18 ms P95 /
      1.42 ms max. The guarded CM5 run recorded `x86=false`, `neon=true`,
      `simd=false`, `rayon=false` and measured 2.69 ms avg / 3.16 ms P95 /
      3.68 ms max.
- [ ] Continue the feature-reporting path by adding target architecture and
      target-feature strings to the same report area, so NEON/AVX codegen can
      be audited independently from Cargo feature names.
- [ ] Improve acceleration reporting generally by adding a small backend
      consistency table that compares the active feature rows against the
      binary target triple and warns when a report name suggests a backend that
      was not actually compiled in.
- [ ] Improve report provenance generally by including the binary build target
      triple and rustc version in CM5 reports.
- [ ] Reduce mask tail on frame 55 and frame 90. Target: mask max below
      1.10 ms on CM5 in the normal non-substage-timed gate.
- [ ] Add ROI Suzuki setup diagnostics separating per-ROI row setup, contour
      tracing, approximation/filtering, and decode handoff. Include worst-frame
      ROI area and ROI count correlation.
- [x] Reduce ROI Suzuki hot-path reporting overhead without capping ROIs,
      fusing stages, or changing the contour algorithm.
      Added a named `roi_report_mode=fast_no_report` path for primitive
      benchmarks that need candidate quads but not a per-ROI candidate report.
      The path reuses the same Suzuki external contour tracing and contour quad
      extraction, but avoids per-ROI report construction and metrics cloning.
      x86 output check: the first ten CSV fields through detections matched
      `roi_report_mode=reported` exactly over the 200-frame fixture.
      x86 result:
      `metrics/current/component_prefilter_roi_fast_no_report_x86_1280x800_200f.md`.
      ROI quads moved from 212.94 us avg / 576.05 us max to 208.74 us avg /
      570.05 us max. Estimated total moved from 919.48 us avg / 1.48 ms max
      to 910.04 us avg / 1.37 ms max.
      CM5 result:
      `metrics/current/cm5/component_prefilter_roi_fast_no_report_cm5_neon_1280x800_200f.md`.
      Estimated total moved from the prior strict run's 2.83 ms avg / 3.36 ms
      P95 / 4.28 ms max / 51 frames over 3 ms to 2.78 ms avg / 3.30 ms P95 /
      3.96 ms max / 34 frames over 3 ms. ROI averaged 543.32 us with 1.51 ms
      max. This is keepable but still not enough for the hard 3 ms ceiling.
- [x] Add a benchmark-visible ROI contour algorithm selector and reject the
      `link_runs_external` ROI mode for this detector path as currently
      implemented.
      The local report
      `metrics/current/component_prefilter_roi_link_runs_x86_1280x800_200f.md`
      showed faster ROI timing, but it emitted zero candidate quads where
      Suzuki emitted valid quads and detections. It is not a valid replacement
      for the current ROI quad stage without further correctness work.
- [x] Continue down the ROI no-report path by adding an `apply_roi_quads_into`
      API that writes directly into caller-owned `ArucoQuads`, avoiding the
      temporary per-ROI quad list copy before extending the aggregate output.
      Added `CandidateQuadFinder::apply_roi_quads_into` and switched
      `roi_report_mode=fast_no_report` to write directly into the aggregate
      `ArucoQuads`. It preserves the same Suzuki external contour tracing and
      contour quad extraction, and only removes the temporary per-ROI
      `ArucoQuads` handoff. x86 output columns through detections matched the
      prior fast-no-report run exactly.
      x86 result:
      `metrics/current/component_prefilter_roi_quads_into_x86_1280x800_200f.md`.
      This was noisy/slightly worse locally: ROI averaged 215.23 us versus
      205.41 us in the immediate x86 control run.
      CM5 result:
      `metrics/current/cm5/component_prefilter_roi_quads_into_cm5_neon_1280x800_200f.md`.
      ROI was essentially neutral/slightly better versus the immediate CM5
      NEON mask-write run: 544.47 us avg / 916.89 us P95 / 1.44 ms max versus
      546.55 us avg / 922.22 us P95 / 1.45 ms max. Keepable as API cleanup,
      not a major speed win.
- [ ] Continue the ROI direct-output path by adding a benchmark-only
      allocation counter around `ArucoQuads` growth, proving whether the new
      API reduces allocation churn on worst ROI frames.
- [x] Improve ROI generally by letting the caller pre-reserve aggregate quad
      capacity from the survivor ROI count before tracing starts, avoiding
      repeated small vector growth when many ROIs emit candidates.
      Tested and rejected for now. A one-line `roi_quads.items.reserve(
      merged_roi_count)` preserved counts but did not improve the full path.
      x86 result:
      `metrics/current/component_prefilter_roi_quad_reserve_x86_1280x800_200f.md`.
      CM5 rejected result:
      `metrics/current/cm5/component_prefilter_roi_quad_reserve_cm5_neon_1280x800_200f.md`.
      Compared with the kept tail-combo/counter shape, CM5 total was slightly
      worse/noisier at 2.74 ms avg / 3.30 ms P95 / 4.11 ms max / 34 frames over
      3 ms, despite ROI avg being effectively neutral at 545.45 us. The code
      change was reverted; only the report is kept.
- [ ] Continue the ROI allocation path by adding an allocation/capacity-growth
      counter before trying more reserves, so future changes are justified by
      measured reallocations rather than guessing.
- [ ] Improve ROI generally by reusing per-ROI contour scratch inside Suzuki
      ROI tracing, which should attack real setup/churn costs instead of only
      reserving the aggregate quad output vector.
- [ ] Improve the ROI system generally by adding a benchmark output-integrity
      gate for ROI algorithm/report modes: candidate quad count, detection
      count, and frame-level detection differences must be reported beside the
      timing table before a faster mode can be treated as valid.
- [ ] Reduce ROI Suzuki tail without capping ROIs: reuse row buffers, avoid
      repeated per-ROI setup, skip empty ROI rows faster, and remove avoidable
      allocation/metadata churn.
- [ ] Audit ROI merge/pad behavior on worst ROI frames. Improve merge/pad
      policy only if it avoids bloated search regions without discarding
      candidate data or changing detector semantics.
- [ ] Prove the final strict CM5 path has zero frames above 3 ms on the
      200-frame fixture. Report average, P50, P95, max, and worst 20 frames.

## Mask Prep Tasks

- [x] Audit the current radius-3 adaptive mean NEON and x86 row kernels for
      wasted scalar work, especially edge handling, column-sum updates, and
      threshold comparison/writeback.
- [x] Add a report that separates adaptive mean threshold time into column-sum
      update, row threshold/write, and edge-row handling on x86 and CM5.
- [x] Add x86 AVX2 stride-1 column update kernels for radius-3 adaptive mean.
      Reported x86 column update moved from ~80.70 us to ~59.26 us, and total
      instrumented mask prep moved from ~348.18 us to ~327.08 us.
- [x] Test shifted-load NEON threshold row reduction and reject it. It
      regressed CM5 mask prep from ~1.14 ms to ~1.21 ms, so the change was
      removed.
- [x] Prototype a scalar/SIMD-friendly exact band API for adaptive thresholding:
      each band receives halo rows, writes only owned rows, and produces the
      same mask as the full-frame path. Do not wire this to rayon yet.
- [x] Compare exact banded adaptive mean output byte-for-byte against the
      current full-frame mask over the 200-frame fixture.
- [x] Benchmark exact banded adaptive mean in a single-thread loop to measure
      API overhead before any future scheduler is considered.
      Reports:
      `metrics/current/mask_prep_x86_bands1_dump_1280x800_200f.md` and
      `metrics/current/mask_prep_x86_bands4_dump_1280x800_200f.md`.
      Exact-output proof:
      `metrics/current/mask_prep_banded_output_compare_1280x800_200f.md`.
      The emitted 200-frame masks matched byte-for-byte. Four sequential bands
      measured ~338.96 us avg versus ~330.66 us avg for the full-frame path,
      so the split API is correct but currently costs ~8.30 us on x86 because
      each band reinitializes its column halo.
- [x] Research and prototype a reusable high-pass/box-local segmentation mode
      for marker-style masks, with explicit naming and output comparison
      against current adaptive mean. This must live in `eidos-mask`, not in a
      detector.
      Added `BoxLocalHighPassThreshold(radius, dark_contrast)`, which names the
      current marker-mask rule directly: foreground means the pixel is darker
      than its local box mean by more than `dark_contrast`. It currently
      delegates to the optimized radius-3 adaptive-mean backend, so it changes
      API semantics without changing output. Report:
      `metrics/current/box_local_high_pass_compare_x86_1280x800_200f.md`.
- [x] Keep adaptive threshold scratch under 100 KiB where possible; document any
      mode that needs more.
      Radius-3 native/NV12/YUYV adaptive mean and box-local high-pass use one
      retained `u16` column-sum buffer, about 2.5 KiB at 1280px width. The
      exact band prototype also stays under this target per worker because each
      band owns the same width-sized column buffer.

## CCL Tasks

- [x] Add deeper CCL instrumentation for row scan, run emission, overlap
      resolution, component stat updates, filter application, and final
      compaction.
      Added run-length no-label diagnostics for row-run search, run emission,
      overlap scan, provisional component stat updates, filter checks, and
      final compaction. Report:
      `metrics/current/ccl_run_length_diagnostics_x86_1280x800_200f.md`.
      Note: this report uses metrics-feature per-run timers, so it is a
      diagnostic split rather than a production timing baseline.
- [x] Design a correct band-compatible CCL data model without using rayon:
      per-band components, first/last row run spans, local ids, and a boundary
      merge table.
      Added `CclBandPlan`, `CclBandRange`, `CclBandComponent`,
      `CclBandBoundaryRun`, and `CclBoundaryMerge`, plus tests for contiguous
      band ranges and four/eight-connectivity boundary overlap semantics.
      Report: `metrics/current/ccl_band_data_model_report.md`.
- [x] Implement a single-thread exact banded CCL prototype that processes bands
      sequentially, merges boundaries, and matches the current full-frame CCL
      component stats for accepted candidates.
- [x] Avoid full label images in the banded CCL prototype. Boundary merging
      should use row runs and compact component ids.
      Added an exact sequential banded run-length CCL prototype with deferred
      post-merge filtering. It uses compact local labels plus first/last row
      boundary runs and does not allocate a full label image. Report:
      `metrics/current/ccl_banded_exact_prototype_report.md`.
- [x] Measure single-thread banded CCL overhead versus the current full-frame
      run-length CCL on CM5.
      Corrected production-timing result after moving per-run diagnostic timers
      behind `eidos-mask/ccl-substage-timing`: CM5 run-length CCL averages
      1.28 ms on the loose stress config, while exact 4-band CCL averages
      1.65 ms and uses more scratch. Single-thread banded CCL is not the
      deploy default. Reports:
      `metrics/current/ccl_metrics_split_report.md`,
      `metrics/current/cm5/ccl_metrics_split_run_length_cm5_1280x800_200f.md`,
      and `metrics/current/cm5/ccl_metrics_split_banded4_cm5_1280x800_200f.md`.
- [x] Sweep exact banded CCL band counts on the x86 real-frame fixture.
      4 bands is the current best local speed point: 3.40 ms average CCL and
      4.01 ms average ROI pipeline total. Report:
      `metrics/current/ccl_banded_band_sweep_x86_1280x800_200f.md`.
- [ ] Reduce CCL scratch further by sizing run/component buffers from observed
      fixture maxima and reusing retained storage without over-reserving.
- [ ] Investigate a denser run scanner that emits fewer branches for long
      background spans and dense foreground spans.
- [ ] Add x86 and NEON row-run scan helpers only if they preserve the same CCL
      semantics and improve real fixture timings.
- [ ] Produce a report explaining whether candidate-only CCL can realistically
      hit ~1 ms max on CM5 without directly using rayon.

## ROI Quad Tasks

- [ ] Add ROI quad stage diagnostics separating ROI contour tracing, contour
      approximation, quad filtering, and output assembly.
- [ ] Reuse CCL survivor component stats for cheap rejection before running
      Suzuki on an ROI. This must not cap ROI count or drop valid candidates.
- [ ] Prototype run-boundary export from CCL survivors so ROI quad extraction can
      avoid rescanning the whole ROI mask where possible.
- [ ] Add a reusable component-boundary-to-quad candidate mode in the appropriate
      contour/geometry crate, explicitly named and tested against Suzuki output.
- [ ] Add a cheap bbox/edge-line quad proposal path that falls back to Suzuki
      when confidence is low. Report detection differences and speed deltas.
- [ ] Verify the ROI quad changes on the 0:16-0:26 video window where Eidos had
      flicker versus OpenCV.
- [ ] Keep ROI quad scratch near zero; document any retained buffers and their
      max capacity.

## Validation And Reporting Tasks

- [ ] For every mask/CCL/ROI change, run the 200-frame x86 report first, then
      CM5 only after the local result is proven.
- [ ] Report stage timings as mask, CCL, ROI quads, decode, and estimated total.
- [ ] Report output integrity: mask byte diff, accepted component counts,
      candidate quads, detections, and any frame-level detection differences.
- [ ] Keep generated reports in `metrics/current/` and use names that include
      the operation, backend, resolution, and frame count.
- [ ] Do not compare future split-friendly prototypes as wins unless output
      correctness has been verified against the current path.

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

```sh
sshpass -p root ssh -o StrictHostKeyChecking=no root@172.31.250.1 \
  '/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter \
    --raw-gray /var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw \
    --width 1280 --height 800 --max-frames 200 \
    --roi-ccl run-length \
    --min-width 20 --min-height 20 --min-area 300 \
    --min-extent-percent 15 --max-extent-percent 90 --max-aspect-x100 300 \
    --roi-pad 2 --roi-pad-max 2 \
    --out /var/lib/helios/eidos-opencv-neon/eidos/metrics/<report>.md \
    --csv /var/lib/helios/eidos-opencv-neon/eidos/metrics/<report>.csv'
```
