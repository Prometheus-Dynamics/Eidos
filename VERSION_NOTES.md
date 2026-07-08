# Detector Version Notes

This file tracks meaningful detector/data-path versions for the CM5 regular/golden work.
Only add a version when a real data path, stage boundary, or notable timing/detection result changes.

## V338 existing publish-routing retests rejected - no new default

- Status: rejected; no source default change.
- Why:
  - V336 profile showed `trace_publish`/exact row emission still dominates the emit tail.
  - Retested existing publish-routing gates under V336 because previous rejections predated the accepted movemask change.
- Scout artifact:
  - `metrics/cm5-fastedge-runs-v338-existing-publish-routing/20260708T220139Z_e6f8e2257853_b9936cabf491_1483b6ddc58a/`
  - Cases: current, `FASTEDGE_DIRECT_EXACT_COMPONENT_RUNS=1`, and `FASTEDGE_DIRECT_EXACT_ROW_MAJOR_RUNS=0`.
  - All preserved 1366 detections.
  - First order looked promising:
    - `no_row_major` detect p95 mean about 1.792 ms vs current about 1.971 ms.
    - `no_row_major` `emit_trace_cc_runs` p95 mean about 0.975 ms vs current about 1.144 ms.
    - `component` detect p95 mean about 1.818 ms and `emit_trace_cc_runs` p95 mean about 1.004 ms.
- Reverse verifies:
  - `no_row_major`: `metrics/cm5-fastedge-runs-v338-no-row-major-verify/20260708T220210Z_e6f8e2257853_b9936cabf491_1483b6ddc58a/`
  - `component`: `metrics/cm5-fastedge-runs-v338-component-verify/20260708T220242Z_e6f8e2257853_b9936cabf491_1483b6ddc58a/`
  - Both preserved 1366 detections.
  - `no_row_major` failed reverse: detect p95 mean about 2.029 ms vs current about 1.900 ms; `emit_trace_cc_runs` p95 mean about 1.200 ms vs current about 1.050 ms.
  - `component` failed reverse: detect p95 mean about 1.998 ms vs current about 1.898 ms; `emit_trace_cc_runs` p95 mean about 1.109 ms vs current about 1.057 ms.
- Lesson:
  - Existing publish-routing alternates are order/noise traps under V336.
  - Do not bake `FASTEDGE_DIRECT_EXACT_ROW_MAJOR_RUNS=0` or `FASTEDGE_DIRECT_EXACT_COMPONENT_RUNS=1`.
  - Future publish work should target the row-major exact emitter internals or reduce the number of single16/grouped masks entering it, not flip these whole-route gates.

## V337 fixed same-cutoff planned replay rejected - code removed

- Status: rejected; code removed.
- Why:
  - Tested fixed planned same-cutoff ops for 2/3/4 adjacent 16px cells sharing one cutoff.
  - The goal was to decide group count once during planning and replay direct fixed NEON readers instead of the dynamic same-cutoff count loop.
- Artifact:
  - `metrics/cm5-fastedge-runs-v337-same-cutoff-fixed/20260708T215640Z_e6f8e2257853_7176dd68d1c3_40607766f054/`
  - Cases: V336 current default vs `FASTEDGE_DIRECT_PLANNED_SAME_CUTOFF_FIXED=1`.
  - Both preserved 1366 detections.
  - Rejected on the target stage: fixed `emit_trace_cc_runs` p95 mean was about 1.123 ms vs 1.068 ms current.
  - Total detect p95 mean was directionally better only because of unrelated variance: fixed about 1.920 ms vs current about 1.954 ms.
- Lesson:
  - Specializing same-cutoff count did not reduce the hot emit path; the extra plan variants/instruction shape were worse where it mattered.
  - Keep V336 and look for wins that reduce actual row replay or push/merge work, not just dynamic count dispatch.

## V336 NEON movemask addv accepted - new default

- Status: accepted default.
- Source defaults:
  - `FASTEDGE_DIRECT_MOVEMASK_ADDV=1` in `tools/fastedge-env/src/lib.rs`.
- What changed:
  - Added an alternate AArch64 movemask reduction for 16-byte threshold masks.
  - Old path used weighted mask plus `vpaddlq_u8 -> vpaddlq_u16 -> vpaddlq_u32`.
  - New default uses weighted mask plus `vaddv_u8` on low/high halves.
  - Exact-output change: the same threshold masks and downstream run pushes are produced.
- Artifacts:
  - Scout A/B: `metrics/cm5-fastedge-runs-v336-movemask-addv/20260708T214939Z_e6f8e2257853_904dc72dd92c_31cb268b046c/`
  - Reverse verify: `metrics/cm5-fastedge-runs-v336-movemask-addv-verify/20260708T215013Z_e6f8e2257853_904dc72dd92c_31cb268b046c/`
  - Baked proof: `metrics/cm5-fastedge-runs-v336-movemask-addv-baked/20260708T215138Z_e6f8e2257853_b9936cabf491_1483b6ddc58a/`
- Results:
  - All runs preserved 1366 detections.
  - Scout: addv detect p95 mean about 1.947 ms vs current about 1.974 ms; `emit_trace_cc_runs` p95 mean about 1.110 ms vs current about 1.174 ms.
  - Reverse verify: addv detect p95 mean about 1.938 ms vs current about 1.985 ms; `emit_trace_cc_runs` p95 mean about 1.102 ms vs current about 1.114 ms.
  - Baked proof: baked addv detect p95 mean about 1.824 ms vs explicit old movemask about 1.998 ms; `emit_trace_cc_runs` p95 mean about 1.020 ms vs explicit old movemask about 1.116 ms.
- Lesson:
  - This is a small but real exact-output emit win, roughly tens of microseconds in regular A/B and about 90-100 us in the baked proof.
  - It does not solve the 1.5 ms p95 target by itself; continue attacking actual row replay/push/merge cost.

## V335 grouped16 cutoff probe rejected - no source default

- Status: rejected; code removed.
- Why:
  - Both read-only sidecars independently identified adjacent 16-wide mixed cells with different cutoffs as the most plausible structural way to reduce repeated `Single16` replay.
  - Implemented an opt-in planned op behind `FASTEDGE_DIRECT_PLANNED_GROUP16_CUTOFFS=1` that grouped consecutive non-full 16px cells after same-cutoff grouping failed.
- First implementation:
  - Combined 2-4 cell masks into one 32/48/64-bit mask and used the existing wide bitmask pusher.
  - Artifact: `metrics/cm5-fastedge-runs-v335-group16-cutoffs/20260708T213625Z_e6f8e2257853_db0f56fcea71_41f2d4658805/`
  - Preserved 1366 and zero detection-set diffs.
  - Rejected on timing: group16 detect p95 mean about 1.872 ms vs 1.768 ms current; `emit_trace_cc_runs` p95 mean about 1.071 ms vs 0.969 ms current.
  - Lesson: the 64-bit mixed-mask pusher is worse than the existing 16-bit LUT pusher for this shape.
- Chunked 16-bit pusher variant:
  - Replayed grouped reads through repeated `push_bitmask16_component_run_entries` to preserve the proven 16-bit push path.
  - First-order artifact: `metrics/cm5-fastedge-runs-v335-group16-cutoffs-chunkpush/20260708T214008Z_e6f8e2257853_3648826f72f4_8994877714e1/`
  - First order looked good: group16 detect p95 mean about 1.759 ms vs 1.992 ms current; `emit_trace_cc_runs` p95 mean about 1.009 ms vs 1.273 ms current; output exact.
  - Reverse artifact: `metrics/cm5-fastedge-runs-v335-group16-cutoffs-chunkpush-verify/20260708T214037Z_e6f8e2257853_3648826f72f4_8994877714e1/`
  - Reverse rejected it as a default: group16 detect p95 mean about 1.883 ms vs 1.890 ms current, but `emit_trace_cc_runs` p95 mean worsened to about 1.063 ms vs 1.034 ms current and average/p50 worsened.
- Pair-only variant:
  - Limited grouping to pairs to avoid larger grouped inner-loop cost.
  - Artifact: `metrics/cm5-fastedge-runs-v335-group16-paironly/20260708T214223Z_e6f8e2257853_c3e6740668a1_5fb0aed50693/`
  - Preserved 1366 and zero detection-set diffs, but worsened timing: detect p95 mean about 1.934 ms vs 1.846 ms current; `emit_trace_cc_runs` p95 mean about 1.129 ms vs 1.055 ms current.
- Lesson:
  - Reducing enum dispatch without reducing actual 16-byte reads is not enough.
  - The combined wide pusher changes the hot push shape in the wrong direction.
  - Next plausible reader-side probes are lower-level NEON work: fixed same-cutoff op variants or movemask/cutoff-vector hoisting. They need to be tested as micro A/B, not baked blindly.

## V334 grouping/routing retest rejected - no new default

- Status: rejected; V332/V333 source baseline remains active.
- Why:
  - Retested structural grouping/routing knobs under the V332 fused planned emit/label baseline because the remaining hot shape is repeated planned row replay, especially `Single16` and grouped-mask reads.
- Scout artifact:
  - `metrics/cm5-fastedge-runs-v334-routing-group-scout/20260708T213105Z_e6f8e2257853_c6fe67e28504_fda4cdaa1624/`
  - Cases: current, `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4`, `FASTEDGE_DIRECT_PLANNED_BITMASKABLE_MAX_ACTIVE_CELLS=48`, `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=40`.
  - All cases preserved 1366 and had zero detection-set diffs.
  - `group4` was the only directionally plausible case in this order: detect p95 mean about 1.804 ms vs 1.837 ms current; `emit_trace_cc_runs` p95 mean about 0.979 ms vs 1.033 ms current.
  - `planned48` and `hybrid40` worsened p95/emit and are rejected.
- Group4 verification:
  - Reverse/5-repeat artifact: `metrics/cm5-fastedge-runs-v334-group4-verify/20260708T213139Z_e6f8e2257853_c6fe67e28504_fda4cdaa1624/`
  - Preserved 1366 and zero detection-set diffs.
  - Still looked slightly positive in reverse order: group4 detect p95 mean about 1.861 ms vs 1.946 ms current; `emit_trace_cc_runs` p95 mean about 1.033 ms vs 1.063 ms current.
- Baked proof:
  - Temporarily changed `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX` default from `8` to `4`.
  - Artifact: `metrics/cm5-fastedge-runs-v334-group4-baked/20260708T213310Z_e6f8e2257853_345e88269f60_711227cacbc9/`
  - Cases: baked default group4 vs explicit old `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8`.
  - Preserved 1366 and zero detection-set diffs, but baked proof failed:
    - group4 detect p95 mean about 2.053 ms vs 1.992 ms old group8.
    - group4 `emit_trace_cc_runs` p95 mean about 1.217 ms vs 1.168 ms old group8.
    - group4 max/p99 and mask p95 were also worse.
  - Default reverted to `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8`.
- Lesson:
  - Group4 remains too noisy/weak to promote. The next candidate needs to reduce `Single16` work more directly, not merely alter auto-group width.
  - Both sidecar reviews independently pointed to grouping adjacent 16-wide mixed cells with different cutoffs as the next structural probe.

## V333 emit follow-up probes rejected - V332 remains baseline

- Status: rejected probes; no V333 source default promoted.
- Kept cleanup/instrumentation:
  - The fused planned-row-label path now merges emit-detail counters whenever `FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1`, independent of row-stage timers. This fixes the V332 fused work-stat zeros and does not alter row output.
  - Counter sanity artifact: `metrics/cm5-fastedge-runs-v332-fused-counter-check/20260708T211825Z_e6f8e2257853_c6fe67e28504_fda4cdaa1624/`
  - Counter sanity result: 1366 detections, restored fused planned-shape counters; p95 had about 14.6k single16 row reads, 5.1k grouped-mask reads, 8.1k planned row runs, and 46 planned bands.
- Rejected probes:
  - `FASTEDGE_DIRECT_PLANNED_DEFAULT_PUSH=1`:
    - Artifact: `metrics/cm5-fastedge-runs-v333-planned-default-push/20260708T212132Z_e6f8e2257853_4450b4f56eaa_dfe0feeafa51/`
    - Preserved 1366 with zero detection-set diffs, but worsened the hot stage: `emit_trace_cc_runs` p95 mean about 1.131 ms vs 1.055 ms current, and average detect time rose. Code removed.
  - `FASTEDGE_DIRECT_FUSE_PLANNED_DIRECT_LABEL_RANGE=1`:
    - First artifact: `metrics/cm5-fastedge-runs-v333-direct-label-range/20260708T212426Z_e6f8e2257853_355ec569ab91_31691c5f6c22/`
    - First order looked positive but was contaminated by current-side spikes.
    - Reverse artifact: `metrics/cm5-fastedge-runs-v333-direct-label-range-verify/20260708T212455Z_e6f8e2257853_355ec569ab91_31691c5f6c22/`
    - Reverse rejected it: direct-label detect p95 mean about 1.891 ms vs 1.818 ms current. Code removed.
  - `FASTEDGE_DIRECT_PLANNED_MERGE_FULL_OPS=1`:
    - Artifact: `metrics/cm5-fastedge-runs-v333-merge-full-ops/20260708T212657Z_e6f8e2257853_14d52e349489_65801302353f/`
    - Preserved 1366 with zero detection-set diffs, but detect p95 mean worsened to about 1.934 ms vs 1.778 ms current; `emit_trace_cc_runs` and relabel variance both moved the wrong way. Code removed.
- Lesson:
  - The remaining planned replay hot loop is very sensitive to extra branch shape; specializing push code did not beat the existing generic helpers.
  - Marker-to-bits is not worth touching right now because the restored fused counters show `trace_emit_single_marker_rows` is zero on the current 78-image regular set.
  - More promising next work is a structural reduction in repeated single16/grouped reads or a different row representation, not more tiny wrapper cleanup.

## V332 accepted planned emit/label fusion baseline

- Status: accepted default baseline for regular and golden detector stack.
- Source defaults:
  - `FASTEDGE_DIRECT_FUSE_PLANNED_ROW_LABEL=1` in `tools/fastedge-env/src/lib.rs`.
- What changed:
  - The planned active-cell row emitter can now replay one row, immediately publish that row's offsets, and label that row before moving on.
  - This removes the old planned branch's separate emit-then-label row pass while preserving the same run order and row offsets.
- CM5 proof:
  - Initial artifact: `metrics/cm5-fastedge-runs-v332-fuse-planned-row-label/20260708T211131Z_e6f8e2257853_fe30d311ff9a_093d498495ae/`
  - Reverse artifact: `metrics/cm5-fastedge-runs-v332-fuse-planned-row-label-verify/20260708T211159Z_e6f8e2257853_fe30d311ff9a_093d498495ae/`
  - Alternating artifact: `metrics/cm5-fastedge-runs-v332-fuse-planned-row-label-alternating/20260708T211232Z_e6f8e2257853_fe30d311ff9a_093d498495ae/`
  - Baked/off proof artifact: `metrics/cm5-fastedge-runs-v332-fuse-planned-row-label-baked/20260708T211426Z_e6f8e2257853_df669dd22bb5_05dddd980915/`
- Baked/off result:
  - Detections: 1366 for all five baked-default repeats and all five fused-off repeats.
  - Detection-set diff: zero missing/extra rows.
  - Baked default detect p95 mean about 1.839 ms vs 2.019 ms fused-off.
  - Baked default `emit_trace_cc_runs` p95 mean about 1.046 ms vs 1.200 ms fused-off.
  - Baked default `trace_publish` p95 mean about 0.675 ms vs 0.838 ms fused-off.
  - Other stages were basically unchanged; the win is specifically emit/publish work shape.
- Caveat:
  - This is a real shave, not the final goal. Regular CM5 p95 is still usually high 1.7s to low 1.9s, so we still need another structural emit/mask-side win to reach 1.5 ms p95 reliably.

## V331 planned-emitter follow-up - no new default yet

- Status: investigation only; no source/default promotion.
- Current cleaned profile:
  - Artifact: `metrics/cm5-fastedge-runs-v331-current-emit-profile/20260708T205531Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
  - Detections: 1366.
  - `trace_publish_row_emit` p95 about 0.442 ms; `trace_slab_cell_fill` p95 about 0.375 ms.
  - Worst frame still `j2`: 60 planned bands, 0 bitset bands, 14187 planned row runs, 24032 single16 rows, `emit_trace_cc_runs_us` 1650.111.
  - Row emit correlates strongest with `trace_emit_single_bitmask16_rows` (about 0.944 in this one-run profile), confirming planned replay/read volume is the target.
- Probes:
  - `FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1`:
    - Artifact: `metrics/cm5-fastedge-runs-v331-unroll-same-cutoff/20260708T205628Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - Preserved 1366 but worsened/noised p95. Reject.
  - `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX` sweep:
    - Artifact: `metrics/cm5-fastedge-runs-v331-auto-group-sweep/20260708T205657Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - `group4` preserved 1366 and improved emit in that order: `emit_trace_cc_runs` p95 mean about 0.945 ms vs 1.034 ms current; detect p95 mean about 1.764 ms vs 1.860 ms current.
    - Reverse artifact: `metrics/cm5-fastedge-runs-v331-auto-group4-verify/20260708T205727Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - Reverse kept 1366 and still improved `emit_trace_cc_runs` p95 mean (about 0.957 ms vs 0.995 ms current), but total detect p95 did not beat current in that order. Promising, not baked.
    - Alternating-order artifact: `metrics/cm5-fastedge-runs-v331-auto-group4-alternating/20260708T210321Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - Alternating five-sample check rejected group4 as a default: detect p95 mean about 1.970 ms vs 1.901 ms current; `emit_trace_cc_runs` p95 mean about 1.150 ms vs 1.054 ms current.
    - `group0` reverse artifact: `metrics/cm5-fastedge-runs-v331-auto-group0-verify/20260708T205757Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - `group0` preserved 1366 but did not beat current in reverse. Reject as default.
  - Previous-row planned emit copy:
    - Artifact: `metrics/cm5-fastedge-runs-v331-planned-copy-identical/20260708T210043Z_e6f8e2257853_60dfe865deeb_4d6aba652e29/`
    - Preserved 1366, but worsened `emit_trace_cc_runs` p95 mean about 1.083 ms vs 0.968 ms current; compare/copy overhead was not worth it. Code removed.
- Lesson:
  - Reducing auto grouping from 8 to 4 looks like the only currently plausible emit-side knob, but it needs a stronger baked/off proof before promotion.
  - Previous-row copying at the planned-span granularity compares too much and does not skip enough work.

## V330 rejected planned-emitter exact-output probes - no new default

- Status: rejected; V328/V329 baseline remains active.
- Why:
  - Continued focused work on `emit_trace_cc_runs`, especially the planned active-cell row replay path.
  - All probes preserved 1366 detections, but none survived baked/reverse timing proof strongly enough to promote.
- Probes:
  - `FASTEDGE_V207_SPAN16_ZERO_PRECHECK=1`:
    - Artifact: `metrics/cm5-fastedge-runs-v330-span16-zero-precheck/20260708T204213Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - Preserved 1366, but the p95 improvement was small/mixed: detect p95 mean about 1.839 ms vs 1.859 ms control, while decode/boundary noise worsened. Not baked.
  - Planned `merge_gap=1` fast-push specialization:
    - Artifact: `metrics/cm5-fastedge-runs-v330-gap1-fast-push/20260708T204654Z_e6f8e2257853_165d07d2f627_529cc578790e/`
    - Preserved 1366 but worsened emit and total p95: `emit_trace_cc_runs` p95 mean about 1.101 ms vs 1.052 ms control. Code removed.
  - Planned full-cell coalescing and tail-offset cleanup:
    - First artifact: `metrics/cm5-fastedge-runs-v330-planned-exact-small/20260708T205003Z_e6f8e2257853_e1d0fbead777_3dded5339947/`
    - Initial full+tail looked promising: detect p95 mean about 1.778 ms vs 1.869 ms control; `emit_trace_cc_runs` p95 mean about 0.990 ms vs 1.100 ms control.
    - Verification artifact: `metrics/cm5-fastedge-runs-v330-planned-exact-verify/20260708T205037Z_e6f8e2257853_e1d0fbead777_3dded5339947/`
    - Tail-only looked better than control in verification: detect p95 mean about 1.817 ms vs 1.867 ms control.
    - Baked/off proof artifact: `metrics/cm5-fastedge-runs-v330-tail-offsets-baked/20260708T205249Z_e6f8e2257853_2374f58242d0_3e7757524760/`
    - Baked proof failed: default tail-offset path had detect p95 mean about 1.849 ms vs 1.734 ms with `FASTEDGE_DIRECT_PLANNED_TAIL_OFFSETS=0`; `emit_trace_cc_runs` also worsened, about 0.998 ms vs 0.964 ms. Code/default removed.
- Lesson:
  - Planned replay has real variance. Single-run wins around duplicate offset stores or tiny push specialization are not reliable enough.
  - The next attempt needs a larger exact-output work-shape change with a direct row-emitter substage win, or deeper per-frame correlation for why the planned path swings.

## V329 rejected emit/gap investigation - no new default

- Status: rejected probes; V328 remains the active baseline.
- Why:
  - Focused on `emit_trace_cc_runs` / `trace_publish_row_emit` after V327/V328 left regular CM5 p95 around the high 1.7s to 1.9s.
  - Detailed row profiling showed the hot substage is row emit/slab fill, not row label:
    - Artifact: `metrics/cm5-fastedge-runs-v329-row-profile/20260708T202403Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - `trace_publish_row_emit` p95 about 0.365 ms in that profiled run.
    - `trace_publish_row_label` p95 about 0.113 ms.
  - Emit detail showed worst frames are often planned-row heavy, not just slab-bitset heavy:
    - Artifact: `metrics/cm5-fastedge-runs-v329-emit-detail/20260708T202434Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - `j2`: 60 planned bands, 0 bitset bands, 14187 emitted row runs, 1.337648 ms `emit_trace_cc_runs`.
- Rejected probes:
  - Label/report counter skip:
    - Artifact: `metrics/cm5-fastedge-runs-v329-skip-label-report/20260708T202048Z_e6f8e2257853_3c0aed3b95d2_8b659ca84367/`
    - Preserved 1366, but p95 worsened/noised versus counter-on control. Code removed.
  - Label/range/split knobs:
    - Artifact: `metrics/cm5-fastedge-runs-v329-label-split-sweep/20260708T202308Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - `FASTEDGE_DIRECT_LABEL_RANGE_APPLY=0` looked good in the first order but failed reverse verification:
      - Reverse artifact: `metrics/cm5-fastedge-runs-v329-label-range-off-verify/20260708T202342Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - `FASTEDGE_DIRECT_REUSE_RAW_PREV_LABELS=0` preserved detections but was massively slower, around 4.8-4.9 ms p95.
  - Planned/bitset threshold routing:
    - Artifact: `metrics/cm5-fastedge-runs-v329-planned-bitset-sweep/20260708T202528Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - Forcing bitset, planned-only, and lower hybrid thresholds all preserved 1366 but did not beat the current hybrid routing.
  - Gap pre-fill and pregrouping:
    - `FASTEDGE_DIRECT_FILL_RUN_GAPS=1`: `metrics/cm5-fastedge-runs-v329-fill-gap-sweep/20260708T202633Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`; preserved 1366 but slower.
    - Pregroup/pair/quad and gap2-off sweep: `metrics/cm5-fastedge-runs-v329-group-gap-sweep/20260708T202731Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - `pregroup_pair_any` dropped to 1355; `pregroup_quad` dropped to 1221. Reject.
  - 16-bit single-run fast path:
    - Artifact: `metrics/cm5-fastedge-runs-v329-single-run-fast/20260708T203125Z_e6f8e2257853_d3e34e2f443d_4edbee7d0516/`
    - Preserved 1366 but was noisier/slower than control. Code removed.
  - Planned output reserve:
    - Artifact: `metrics/cm5-fastedge-runs-v329-planned-reserve/20260708T203329Z_e6f8e2257853_42c08d724b51_52b5098bd54a/`
    - Preserved 1366 but was not a clean/reverse-proven timing win. Code removed.
  - Active-cell selector filters:
    - Artifact: `metrics/cm5-fastedge-runs-v329-active-cell-scout/20260708T203400Z_e6f8e2257853_42c08d724b51_52b5098bd54a/`
    - `mix11` dropped to 1364. Low-contrast full-cell and isolated-full variants preserved 1366 but barely reduced active-cell volume and did not show a timing win.
  - Run-shape/gap sweep:
    - Artifact: `metrics/cm5-fastedge-runs-v329-run-shape-sweep/20260708T203554Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - `FASTEDGE_DIRECT_RUN_MERGE_GAP=3` with gap2 off looked fast and stable at 1368 detections, but visual proof rejected it:
      - Visual artifact: `metrics/cm5-fastedge-runs-v329-gap3-visual/20260708T203702Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
      - `j3` and `cap010` add obvious false positives; `m4` loses a real bottom-left tag. Reject despite speed.
- Lesson:
  - The remaining emit win is unlikely to come from tiny branch/LUT/report-counter changes. The current pending-run and 8-bit LUT expansion are already competitive on CM5.
  - Wider merge gaps reduce time by changing topology and creating false positives/lost real tags, so they are not a valid shortcut.
  - Next promising direction is a true work-shape change that preserves topology, probably reducing planned-row replay volume before rows are expanded, or replacing planned replay with a row-local representation that does not alter component geometry.

## V328 accepted small shave - disable guarded corner select by default

- Status: accepted small default change.
- Source default:
  - Change `EIDOS_DETECTION_GUARDED_CORNER_SELECT` from `1` to `0` in `tools/fastedge-env/src/lib.rs`.
- Why:
  - V327 final postprocess p95 was mostly final corner postprocess.
  - `guarded_refine_detection_corners_if_enabled` was enabled by default but produced byte-identical final detections on the regular 78-image CM5 set, so it was non-contract work for the current baseline.
- Visual/geometry proof:
  - Artifact: `metrics/cm5-fastedge-runs-v328-guarded-off-visual/20260708T200904Z_e6f8e2257853_d82f98ad5d16_52c137ea0caf/`
  - Compared `v327_control` vs `guarded_off`.
  - Detection-set diff: 0 missing/extra rows.
  - Full `detections_all.csv` diff: empty.
  - Corner disagreement analysis with `--min-max-px 1.0 --min-score 0.005`: 0 rows.
  - Analysis CSV: `metrics/cm5-fastedge-runs-v328-guarded-off-visual/latest/analysis/guarded_off_corner_disagreements.csv`.
- Accepted CM5 proof:
  - Artifact: `metrics/cm5-fastedge-runs-v328-guarded-off-baked/20260708T201320Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
  - Fresh baked-default comparison, five repeats, `--threads 2`:
    - `v328_default_guarded_off` detections: 1366 on all repeats, no detection-set diffs.
    - `guarded_on` detections: 1366 on all repeats, no detection-set diffs.
    - default p95: 1.861111 / 1.849848 / 1.681674 / 1.983247 / 1.847573 ms, mean 1.844691 ms.
    - explicit old guarded-on p95: 1.773865 / 2.062358 / 1.763718 / 2.088978 / 1.839837 ms, mean 1.905751 ms.
    - Mean p95 shave: about 0.0611 ms. Timing is noisy, but stage movement is clean.
  - Stage p95 direction in the baked run:
    - `final_corner_postprocess` mean p95 moved from 0.057950 ms to 0.043228 ms.
    - `final_postprocess` mean p95 moved from 0.090468 ms to 0.073054 ms.
- Rejected/avoid data collected during this pass:
  - `FASTEDGE_DIRECT_PAR_RELABEL_GEOM=1` preserved 1366 but worsened p95; do not promote.
  - `FASTEDGE_DIRECT_RELABEL_LAZY_BOUNDS=1` dropped detections to 667; reject.
  - `FASTEDGE_APPEND_COMPONENT_BOUNDARY_EXTREMA_QUADS=0` dropped detections to 1304; reject.
  - `FASTEDGE_LIVE_SKIP_DETECTION_DEDUP=1` changed output to 1387 detections; reject.
  - `FASTEDGE_LIVE_SKIP_FINAL_GEOM_CLEANUP=1` changed output to 1373 detections; reject.
  - `EIDOS_DETECTION_SPIKE_CORNER_REPAIR=0` preserved detections but was not a clean timing win.
  - `EIDOS_DETECTION_FRAME_CLIPPED_CORNER_REPAIR=0` preserved detections but is not promoted; it may be corner-quality relevant and was not cleaner than guarded-off.
  - Failed-local retunes were rechecked on V328:
    - Artifact: `metrics/cm5-fastedge-runs-v328-failed-local-retune/20260708T201512Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`
    - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_AFTER_TRANSFORMS=0`, `FASTEDGE_LIVE_FAILED_QUAD_LOCAL_PREGATE_MIN_DELTA=0`, and the combination all preserved 1366 in the quick sweep.
    - Reverse proof for no-delta: `metrics/cm5-fastedge-runs-v328-failed-no-delta-verify/20260708T201535Z_e6f8e2257853_c3594b960f2d_b35697abd1bc/`.
    - No-delta preserved 1366 but did not beat V328 control in reverse order, so it is not promoted.
- Lesson:
  - Continue looking for enabled repair/accounting stages that produce identical final detections on the regular set. Require row-identical detection output or visual/corner proof before accepting any corner-path speedup.

## V327 accepted small shave - skip run mask pixel counts by default

- Status: accepted small default change, plus rejected emit probes.
- Source default:
  - Add `FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1` to `tools/fastedge-env/src/lib.rs`.
  - No detector code path was changed for this accepted part; the existing run emitter already supported skipping per-run mask pixel count accumulation.
- Why:
  - V324/V326 data showed the hot emit path spends much of its time expanding/publishing row runs. Pixel-count accumulation is not part of the detection contract for the current regular detector output, so it is cheap to remove if detections stay identical.
- Accepted CM5 proof:
  - Artifact: `metrics/cm5-fastedge-runs-v327-skip-counts-baked/20260708T200349Z_e6f8e2257853_d82f98ad5d16_52c137ea0caf/`
  - Fresh baked-default comparison, five repeats, `--threads 2`:
    - `v327_default_skip_counts` detections: 1366 on all repeats, no detection-set diffs.
    - `skip_counts_off` detections: 1366 on all repeats, no detection-set diffs.
    - default p95: 1.774401 / 1.911764 / 1.790746 / 1.920089 / 1.911291 ms, mean 1.861658 ms.
    - explicit old behavior p95: 1.953077 / 1.907204 / 1.956828 / 1.749900 / 1.884163 ms, mean 1.890234 ms.
    - Mean p95 shave: about 0.0286 ms. This is a real but small win, not the sub-1.5 breakthrough.
  - Stage p95 direction in the baked run:
    - `emit_trace_cc_runs` mean p95 moved from about 1.052545 ms with counts on to about 1.028812 ms with counts skipped.
    - `trace_publish` mean p95 moved from about 0.684185 ms to about 0.664121 ms.
- Rejected/weak probes in this pass:
  - Planned row-local bitset code probe:
    - Added an env-gated planned emitter path that ORed planned row masks into a row-local bitset and scanned once per row.
    - Artifacts:
      - `metrics/cm5-fastedge-runs-v327-planned-row-bitset/20260708T195430Z_e6f8e2257853_e2aea292c38e_001c27126f90/`
      - `metrics/cm5-fastedge-runs-v327-planned-row-bitset-dirty/20260708T195648Z_e6f8e2257853_8a059b0e24d3_8c061e821845/`
    - Both preserved 1366 detections, but p95 regressed/noised worse than same-binary control. Code removed.
  - `FASTEDGE_DIRECT_SINGLE16_SPARSE_TZ=1` code probe:
    - Replaced low-popcount `Single16` mixed mask expansion with a trailing-zero run walker.
    - Artifact: `metrics/cm5-fastedge-runs-v327-single16-sparse-tz/20260708T195844Z_e6f8e2257853_2666ecdc759b_815ca2a8986f/`
    - Preserved 1366, but did not beat control. Code removed.
  - Existing slab dirty scan gates:
    - Artifacts:
      - `metrics/cm5-fastedge-runs-v327-slab-scan-shape/20260708T195912Z_e6f8e2257853_2666ecdc759b_815ca2a8986f/`
      - `metrics/cm5-fastedge-runs-v327-dirty-scan-verify/20260708T195932Z_e6f8e2257853_2666ecdc759b_815ca2a8986f/`
    - `FASTEDGE_DIRECT_SLAB_BITSET_SCAN_ALL_ROWS=0,FASTEDGE_DIRECT_SLAB_BITSET_DIRTY_SCAN=1` preserved 1366 and sometimes looked slightly better, but reverse five-repeat verification was only a weak/noisy ~0.02 ms effect. Not promoted.
  - Lower planned cutoff / dirty-scan combos:
    - Artifacts:
      - `metrics/cm5-fastedge-runs-v327-plan-lower-sweep/20260708T195020Z_e6f8e2257853_5b7ef5a1945d_495e69eac3ee/`
      - `metrics/cm5-fastedge-runs-v327-dirty-plan-combo/20260708T195957Z_e6f8e2257853_2666ecdc759b_815ca2a8986f/`
      - `metrics/cm5-fastedge-runs-v327-dirty-plan48-verify/20260708T200016Z_e6f8e2257853_2666ecdc759b_815ca2a8986f/`
    - All preserved 1366, but reverse verification did not hold. Keep V324 cutoff defaults: hybrid 48, planned bitmaskable 56.
- Lesson:
  - The current 8-bit LUT and pending-run expansion are already competitive; replacing them with extra branching/scanning is not a free win.
  - The accepted skip-count shave confirms that removing non-contract metadata work is valuable. Keep looking for other counters/accounting/finalization work that is not used by downstream detection decisions.

## V326 rejected - emit micro-probes and selective bitmaskable retune

- Status: rejected probes; no new source default accepted.
- Why:
  - Continued the focused strike on `emit_trace_cc_runs` after V324/V325 showed p95 still dominated by planned row replay / slab fill and mixed-mask expansion.
  - Tried only behavior-preserving or env-only changes, with detection count required to stay at 1366.
- Probes:
  - Pending-merge ordered comparison:
    - Changed the hot pending-run merge check from `pending_x1.saturating_add(merge_gap) >= x0` to an ordered `pending_x1 >= x0 || x0 - pending_x1 <= merge_gap` shape.
    - Artifact: `metrics/cm5-fastedge-runs-v326-pending-merge-ordered/20260708T193618Z_e6f8e2257853_9a4ed40b819d_fe28a3e5acc0/`
    - Preserved 1366, but p95 was worse/noisier and `emit_trace_cc_runs` did not improve. Code reverted.
  - Mixed-mask carry-clear:
    - Briefly started to retest clearing mixed-mask runs with a carry operation instead of `bit_mask_u64(end)`.
    - Aborted and reverted after notes showed this was the already-rejected V74 fast-run-expand idea.
  - Selective bitmaskable planned cutoff:
    - Env-only current-binary test of `FASTEDGE_DIRECT_PLANNED_BITMASKABLE_MAX_ACTIVE_CELLS=64` and `=72`.
    - Artifact: `metrics/cm5-fastedge-runs-v326-bitmaskable-retune/20260708T194035Z_e6f8e2257853_5b7ef5a1945d_495e69eac3ee/`
    - All cases preserved 1366, but cutoff64 and cutoff72 both added p95 tails versus the same-binary default56:
      - default p95: 1.883449 / 1.780932 / 1.805234 ms.
      - bitmaskable64 p95: 1.786109 / 2.124974 / 2.157247 ms.
      - bitmaskable72 p95: 1.763552 / 2.010186 / 2.106046 ms.
    - Reject; keep `FASTEDGE_DIRECT_PLANNED_BITMASKABLE_MAX_ACTIVE_CELLS=56`.
  - 8-bit LUT zero/full guard:
    - Added zero/full byte fast exits inside `push_bitmask8_lut_component_run_entries`.
    - Artifact: `metrics/cm5-fastedge-runs-v326-byte-lut-zero-full/20260708T194232Z_e6f8e2257853_094d6f813740_824c6319981f/`
    - Preserved 1366, but p95 cluster worsened versus V324: 1.829542 / 1.920929 / 1.935147 / 1.852118 / 1.790175 ms. Code reverted.
- Result:
  - No V326 source change stays.
  - The useful data point is that tiny branch-shape changes in the mixed-mask/pending path are not paying on CM5; the remaining win likely needs a real work-shape reduction, not another local branch micro-optimization.

## V325 rejected probes - failed-local, mask-prep, and split-shape sweeps after V324

- Status: rejected env/code-path probes; no new source default accepted.
- Why:
  - After V324, remaining stable p95 buckets are `emit_trace_cc_runs`, `mask_prep`, `decode_post`, `roi_quads`, and `trace_relabel`.
  - Probed whether the failed-local decode rescue work, mask-prep feature flags, or trace split shape could be trimmed without losing the 1366-detection contract.
- CM5 artifacts:
  - Failed-local broad probes:
    - `metrics/cm5-fastedge-runs-v325-failed-local-probes/20260708T192430Z_e6f8e2257853_5b7ef5a1945d_495e69eac3ee/`
  - Failed-local split-kind probes:
    - `metrics/cm5-fastedge-runs-v325-split-kind-probes/20260708T192541Z_e6f8e2257853_5b7ef5a1945d_495e69eac3ee/`
  - Failed-local pregate probes:
    - `metrics/cm5-fastedge-runs-v325-failed-pregate-probes/20260708T192638Z_e6f8e2257853_5b7ef5a1945d_495e69eac3ee/`
  - Mask-prep probes:
    - `metrics/cm5-fastedge-runs-v325-mask-prep-probes/20260708T192802Z_e6f8e2257853_5b7ef5a1945d_495e69eac3ee/`
  - V324 detailed emit profile:
    - `metrics/cm5-fastedge-runs-v324-profile-detail/20260708T192901Z_e6f8e2257853_5b7ef5a1945d_495e69eac3ee/`
  - Trace split-shape probes:
    - `metrics/cm5-fastedge-runs-v325-split-shape-probes/20260708T192933Z_e6f8e2257853_5b7ef5a1945d_495e69eac3ee/`
- Results:
  - Failed-local is required for the current 1366 contract:
    - `FASTEDGE_LIVE_FAILED_QUAD_LOCAL_SEARCH=0` dropped to 1332.
    - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_VARIANTS=0` dropped to 1339.
    - Individual split families are also contributing: disabling parallelogram dropped to 1356, side to 1364, base-translate to 1360, scaled-translate to 1364.
  - Failed-local trimming also lost detections:
    - split attempts 24 dropped to 1362.
    - split attempts 32 dropped to 1365.
    - failed-local edge refine off dropped to 1365.
    - failed-local transforms off dropped to 1364.
  - Pregate tuning did not produce a safe speed win:
    - point-only preserved 1366 but was slower/noisier.
    - no-delta preserved 1366 but did not reliably lower `failed_local_split_build`.
    - stricter 16/18 dropped to 1365.
    - no point check dropped to 1340.
  - Mask-prep env toggles preserved 1366 but did not beat V324:
    - disabling `FASTEDGE_CELL16_STATS_HOT4`, `FASTEDGE_CELL16_APPROX_MEAN`, `FASTEDGE_CELL_STATS_REGULAR_COPY`, or `FASTEDGE_PAR_CELL16` was mixed/worse.
  - Trace split shape did not beat V324:
    - `FASTEDGE_DIRECT_SPLIT_BANDS=4` was much worse.
    - `FASTEDGE_DIRECT_SPLIT_BANDS=3`, 50% split, and 55% split preserved 1366 but were mixed/noisy and not a clean p95 improvement.
  - V324 detailed emit profile with row timers confirmed the remaining emit cost is row emit/slab fill:
    - `trace_publish_row_emit` mean p95 0.448 ms.
    - `trace_slab_cell_fill` mean p95 0.385 ms.
    - `trace_publish_row_label` mean p95 0.106 ms.
- Decision:
  - Keep V324 as the active baseline. Failed-local is expensive but currently carries real detections; split shape and mask toggles are not safe wins. Next serious work should target a behavior-preserving row-emitter/slab-fill improvement or replace failed-local with cheaper equivalent corner/quad quality upstream.

## V324 accepted - compact planned row replay entries

- Status: accepted and baked into the default regular detector path.
- Code shape:
  - Kept the V320 detector stack and planned/slab routing.
  - Changed `PlannedActiveCellRowEmit` replay entries to store compact `u32/u8` payloads instead of repeated `usize` fields.
  - Removed the stored `GroupedActiveCellBitsSpec` from each planned op; replay reconstructs the tiny spec from compact fields.
  - Planned replay iterates entries by reference instead of copying the full enum for every row.
- Why:
  - V320 detailed profiling showed the emit tail lives in planned row replay / `trace_publish`, with p95 `emit_trace_cc_runs` around 1 ms and occasional 2 ms wall tails.
  - Planned bands dominate normal frames, so reducing per-op replay payload/cache pressure is a safer target than adding more masking or downstream rescue work.
- CM5 artifacts:
  - Compact planned default:
    - `metrics/cm5-fastedge-runs-v324-compact-plan-default/20260708T192159Z_e6f8e2257853_5b7ef5a1945d_495e69eac3ee/`
  - Intermediate probes:
    - `metrics/cm5-fastedge-runs-v322-empty-prev-label-fastpath/20260708T191139Z_e6f8e2257853_2766f10dfab2_90dcf4c58f75/`
    - `metrics/cm5-fastedge-runs-v322-emit-probes/20260708T191341Z_e6f8e2257853_2766f10dfab2_90dcf4c58f75/`
    - `metrics/cm5-fastedge-runs-v322-span16-zero-retest/20260708T191411Z_e6f8e2257853_2766f10dfab2_90dcf4c58f75/`
    - `metrics/cm5-fastedge-runs-v322-bitset-nonzero-retest/20260708T191435Z_e6f8e2257853_2766f10dfab2_90dcf4c58f75/`
    - `metrics/cm5-fastedge-runs-v323-nonzero-planref/20260708T191720Z_e6f8e2257853_65416d3e2ecf_55fffde17423/`
    - `metrics/cm5-fastedge-runs-v323-online-geom-probe/20260708T191909Z_e6f8e2257853_ff4b918e8d63_5503864f5209/`
    - `metrics/cm5-fastedge-runs-v323-planref-default-confirm/20260708T191930Z_e6f8e2257853_ff4b918e8d63_5503864f5209/`
- Result:
  - V324 compact planned default preserved 1366 detections on all five repeats.
  - V324 detect p95: 1.714075, 1.747319, 1.738313, 1.880713, 1.769339 ms.
  - V324 mean stage p95:
    - `emit_trace_cc_runs`: 0.988517 ms.
    - `trace_publish`: 0.658543 ms.
    - `trace_relabel`: 0.176129 ms.
    - `decode_post`: 0.282225 ms.
  - Compared with V320 baked mean stage p95:
    - `emit_trace_cc_runs`: 1.077690 ms.
    - `trace_publish`: 0.701665 ms.
    - `detect_wall`: 1.871080 ms.
  - Compared with the V323 plan-reference-only confirm, compact entries removed the 2.43 ms p95 tail and lowered mean `emit_trace_cc_runs` p95 from 1.202491 ms to 0.988517 ms.
- Rejected during this pass:
  - Empty previous-row label fast path: preserved detections but p95 was mixed/noisy; code removed.
  - `FASTEDGE_V207_SPAN16_ZERO_PRECHECK=1`: preserved detections but reverse retest was not better.
  - `FASTEDGE_DIRECT_SLAB_BITSET_NONZERO_ROWS=1,FASTEDGE_DIRECT_SLAB_BITSET_SCAN_ALL_ROWS=0`: preserved detections but isolated V323 A/B was a wash/slightly worse (`emit_trace_cc_runs` mean p95 1.038593 vs 1.031483 old scan-all).
  - `FASTEDGE_DIRECT_SLAB_BITSET_DIRTY_SCAN=1`: preserved detections but p95 was worse/mixed.
  - `FASTEDGE_DIRECT_TWO_RANGE_ONLINE_GEOM_SIDECAR=1,FASTEDGE_DIRECT_TWO_RANGE_ONLINE_GEOM_TRUST=1`: rejected hard; detections dropped to 471 and timing worsened.
- Decision:
  - Keep V324 as the new baseline. It is still not the sub-1.5 ms goal, but it is a real emit-path reduction with unchanged detections and the cleanest p95 cluster since V320.

## V321 rejected - slab full-template scratch reuse retest

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_DIRECT_SLAB_FULL_TEMPLATE_REUSE=1`.
  - Reused a scratch `Vec<u64>` for the slab-bitset full-cell template instead of allocating a local `Vec` per bitset band.
- Why:
  - V320 detailed profile still showed `trace_publish_row_emit` and `trace_slab_cell_fill` as the largest emit sub-buckets.
  - Retested the old full-template idea against the V320 baseline even though V290/V293 had already suggested this was not the main bottleneck.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v321-full-template-reuse/20260708T190746Z_e6f8e2257853_6a6418f0059e_a8803120be54/`
- Result:
  - Preserved 1366 detections.
  - V320 default p95: 1.935085, 1.726267, 1.803278, 1.869333, 1.831182 ms.
  - Full-template reuse p95: 2.290512, 1.966702, 1.839402, 2.189726, 1.928985 ms.
- Decision:
  - Reject. The scratch reuse is behavior-preserving but worsens/tails on CM5; the allocation is not the meaningful slab-fill bottleneck.

## V320 accepted - stop retaining active-cell vectors and add selective bitmaskable planned bands

- Status: accepted and baked into the default regular detector path.
- Code shape:
  - Added `FASTEDGE_DIRECT_STORE_ACTIVE_CELLS`, defaulted to `0` in `tools/fastedge-env`.
  - The hot trace publish path no longer keeps the per-band `ThresholdActiveCell` vectors solely for later work-stat counting.
  - Active/full/partial cell counts now travel through the emit reports and `trace_emit_profile`, so `direct_active_cells` metrics remain populated even when storage is disabled.
  - Added `FASTEDGE_DIRECT_PLANNED_BITMASKABLE_MAX_ACTIVE_CELLS`, defaulted to `56`.
  - Planned row emit still handles all bands up to the accepted cutoff48. Bands 49-56 now use planned emit only when every live cell is full, 16-wide bitmaskable, or allowed 8-wide bitmaskable; marker-ish bands stay on the slab-bitset path.
- Why:
  - V318 profile still showed `emit_trace_cc_runs` as the main tail bucket.
  - Per-frame correlation showed the 33-64 active-cell bucket and row-run count dominate the emit tail, while broad hybrid64 was unstable.
  - Retaining active-cell vectors after emit was memory traffic used only for work stats; the detector behavior does not depend on the stored vectors.
- CM5 artifacts:
  - No-active-store A/B:
    - `metrics/cm5-fastedge-runs-v320-no-active-store/20260708T185427Z_e6f8e2257853_8ee42eee3464_a83c32511fb3/`
    - `metrics/cm5-fastedge-runs-v320-no-active-store-reverse/20260708T185450Z_e6f8e2257853_8ee42eee3464_a83c32511fb3/`
  - Counter-fix confirmation:
    - `metrics/cm5-fastedge-runs-v320-no-active-store-countfix/20260708T185843Z_e6f8e2257853_d37ced2da345_2c817526a0bc/`
  - Selective bitmaskable56 A/B:
    - `metrics/cm5-fastedge-runs-v320-no-store-bitmaskable56/20260708T190105Z_e6f8e2257853_ff73f5dae1f1_e63c88400973/`
    - `metrics/cm5-fastedge-runs-v320-no-store-bitmaskable56-reverse/20260708T190133Z_e6f8e2257853_ff73f5dae1f1_e63c88400973/`
  - Baked default:
    - `metrics/cm5-fastedge-runs-v320-baked-no-store-bitmaskable56/20260708T190310Z_e6f8e2257853_c85f9cc5b136_5e2343c45b64/`
- Result:
  - All listed runs preserved 1366 detections.
  - Counter-fix confirmed `direct_active_cells` and `trace_emit_active_cells` remain populated with active-cell storage disabled.
  - Forward selective bitmaskable56 p95: 2.047741, 1.785524, 1.773176, 1.797832, 1.824584 ms.
  - Reverse selective bitmaskable56 p95: 2.200524, 1.858136, 1.873130, 1.771479, 1.752794, 1.779221, 1.956871 ms.
  - Baked default p95: 1.793542, 1.728484, 1.965656, 1.830815, 1.820984, 1.924351, 2.033731 ms.
- Decision:
  - Keep as the next baseline. This is not the final sub-1.5ms goal, but it removes real hot-path memory traffic, narrows the planned-route expansion to bands that should benefit, preserves 1366, and gives a cleaner p95 cluster than V318 baked.

## V319 rejected - hybrid64 retest after V318

- Status: rejected env sweep; no source change.
- Why:
  - V318 lowered mask p95, so retested whether routing 49-64 active-cell bands through the planned emitter could now beat the V308 default cutoff48.
- CM5 artifacts:
  - Forward:
    - `metrics/cm5-fastedge-runs-v319-hybrid64-after-v318/20260708T184456Z_e6f8e2257853_cc7b8e1f5e18_0012e0c3b1e1/`
  - Reverse:
    - `metrics/cm5-fastedge-runs-v319-hybrid64-after-v318-reverse/20260708T184520Z_e6f8e2257853_cc7b8e1f5e18_0012e0c3b1e1/`
- Result:
  - Preserved 1366 detections.
  - Forward cutoff64 p95: 1.760219, 1.809504, 2.209905, 2.087797, 2.028124 ms.
  - Forward cutoff48 p95: 2.150432, 1.789836, 1.989860, 2.030236, 1.883935 ms.
  - Reverse cutoff64 p95: 2.182787, 1.962197, 1.825417, 2.032029, 1.881139 ms.
  - Reverse cutoff48 p95: 1.968853, 1.742889, 2.126024, 1.868238, 2.134087 ms.
- Decision:
  - Reject. Cutoff64 still has unstable 2 ms tails and does not clearly beat the V308 cutoff48 default.

## V318 accepted - cache tiny mask-prep row config

- Status: accepted and baked into the default regular detector path.
- Code shape:
  - Added `FastedgeMaskPrepRowConfig` and `fastedge_mask_prep_row_config()`.
  - `run_initial_mask_counts_for_pipeline()` now reads only the two row config values it needs for mask prep (`FASTEDGE_DIRECT_CELL_MIN_DARK` and `FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE`) through a cached `OnceLock` instead of constructing the full `FastedgeDirectRowrunConfig` every frame.
  - Temporary `FASTEDGE_V318_CACHED_MASK_PREP_ROW_CONFIG` was removed after baking.
- Why:
  - V317 showed the grid math itself was not an easy win.
  - Mask-prep profiling still showed a steady p95 bucket with nontrivial unaccounted overhead; this removes repeated broad env/config reads from the hot mask-prep call.
- CM5 artifacts:
  - Forward A/B:
    - `metrics/cm5-fastedge-runs-v318-cached-mask-prep-row-config/20260708T184149Z_e6f8e2257853_f66f692891d0_40040bc5cd09/`
  - Reverse A/B:
    - `metrics/cm5-fastedge-runs-v318-cached-mask-prep-row-config-reverse/20260708T184213Z_e6f8e2257853_f66f692891d0_40040bc5cd09/`
  - Baked default:
    - `metrics/cm5-fastedge-runs-v318-baked-cached-mask-prep-row-config/20260708T184345Z_e6f8e2257853_cc7b8e1f5e18_0012e0c3b1e1/`
- Result:
  - Preserved 1366 detections in forward, reverse, and baked runs.
  - Forward opt-in mask p95: 0.338020, 0.358057, 0.355918, 0.343753, 0.395761 ms.
  - Forward default mask p95: 0.408479, 0.400329, 0.398148, 0.445634, 0.387786 ms.
  - Reverse opt-in mask p95: 0.342786, 0.351598, 0.346999, 0.372117, 0.355445 ms.
  - Reverse default mask p95: 0.402702, 0.407746, 0.393745, 0.398202, 0.387691 ms.
  - Baked default mask p95: 0.343936, 0.368925, 0.344110, 0.344211, 0.380379 ms.
  - Baked detector p95: 2.080520, 1.947458, 2.059098, 1.958511, 1.998178 ms.
- Decision:
  - Keep. It is behavior-preserving for startup-env semantics, removes broad config work from mask prep, and consistently lowers mask p95, though total detector p95 still needs more work.

## V317 rejected - specialized 32/16 cell-stats grid builder

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V317_CELLSTATS_32_16_GRID=1`.
  - Specialized `CellStatsTileGridBuilder` for the live mask-prep shape: `tile_size=32`, `cell_size=16`, `smooth_radius=1`, and regular/shifted `0` or `16` pixel shifts.
  - The specialized path produced the same style of means/min/ranges and reused the existing mean smoother.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v317-cellstats-32-16-grid/20260708T183900Z_e6f8e2257853_51348acbcb79_40a93654afcf/`
- Result:
  - Preserved 1366 detections.
  - Default p95: 1.774594, 2.292415, 2.156167, 1.826103, 1.999385 ms.
  - Opt-in p95: 2.329985, 1.933476, 2.092606, 2.185181, 2.130109 ms.
  - Mask p95 did not improve: default 0.373498, 0.386114, 0.430348, 0.388783, 0.378800 ms; opt-in 0.395228, 0.377039, 0.377915, 0.398323, 0.403105 ms.
- Decision:
  - Reject. The fixed-shape grid builder did not reduce mask p95 and worsened detector p95/tail behavior.

## V316 rejected - failed-local split output cap retest

- Status: rejected env sweep; no source change.
- Why:
  - V315 suggested `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_OUTPUT_PER_SOURCE=4` might preserve 1366 with a slightly cleaner p95 cluster, but V315 reused a stale V314 test binary. V316 rebuilt clean source before retesting.
- CM5 artifacts:
  - Forward:
    - `metrics/cm5-fastedge-runs-v316-split-output-cap-retest/20260708T183428Z_e6f8e2257853_639a14689390_6d657d47766f/`
  - Reverse:
    - `metrics/cm5-fastedge-runs-v316-split-output-cap-reverse/20260708T183455Z_e6f8e2257853_639a14689390_6d657d47766f/`
- Result:
  - Out4 and out5 preserved 1366 detections.
  - Forward out4 p95: 1.833122, 1.845285, 1.834942, 2.029818, 1.819835 ms.
  - Forward control p95: 1.919593, 1.971007, 2.127688, 1.873395, 2.148931 ms.
  - Reverse out4 p95: 2.341643, 1.866968, 1.925261, 1.944818, 1.799423 ms.
  - Reverse control p95: 1.834266, 2.321506, 1.999550, 1.816377, 1.861010 ms.
- Decision:
  - Reject. Out4 preserved detections but did not improve tail stability in reverse order.

## V315 diagnostic - failed-local split prune env sweep

- Status: diagnostic env sweep; no source change.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v315-failed-local-split-prune/20260708T183259Z_e6f8e2257853_639a14689390_fdb49e11e6f0/`
- Result:
  - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE=32` dropped to 1365.
  - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_BASE_TRANSLATE=0` dropped to 1360.
  - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SCALED_TRANSLATE=0` dropped to 1364.
  - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_OUTPUT_PER_SOURCE=4` and `=5` preserved 1366, but needed clean-source retest in V316.
- Decision:
  - Diagnostic only. Attempt/translate pruning loses real detections.

## V314 rejected - precomputed slab bit write placement

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V314_PRECOMPUTED_SLAB_WRITES=1`.
  - Precomputed `x0 / 64` and `x0 % 64` once per bitset active-cell/group and reused that placement for nonzero row writes.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v314-precomputed-slab-writes/20260708T183032Z_e6f8e2257853_dcf4c30a470e_fdb49e11e6f0/`
- Result:
  - Preserved 1366 detections.
  - Default p95: 1.894435, 1.917444, 1.841879, 1.846307, 1.828995 ms.
  - Opt-in p95: 1.903083, 2.182535, 2.233508, 1.918360, 1.815806 ms.
- Decision:
  - Reject. The extra branch/helper shape cost more than the saved division/modulo work.

## V313 rejected - cap post-transform edge refine to remaining failed-local budget

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V313_FAILED_EDGE_REFINE_REMAINING_CAP=1`.
  - Made post-transform failed-local edge-refine skip work when the max8 local variant budget was already full, otherwise pass only the remaining budget.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v313-failed-edge-cap/20260708T182641Z_e6f8e2257853_951d371cbd0c_ad928215b780/`
- Result:
  - Preserved 1366 detections.
  - Default p95: 2.031199, 1.766595, 2.117513, 1.781224, 1.876866 ms.
  - Opt-in p95: 2.110242, 1.810914, 1.917105, 1.778521, 1.859042 ms.
- Decision:
  - Reject. It removed plausible dead work but did not produce a clear p95 win.

## V312 rejected - default slab scan branch specialization

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V312_SLAB_DEFAULT_SCAN_FASTPATH=1`.
  - Pulled the default slab scan shape (`dirty_scan=0`, `nonzero_row_scan=0`, `scan_all_rows=1`, `fast_scan=1`) out of the generic per-row branch ladder.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v312-slab-default-scan-fastpath/20260708T182436Z_e6f8e2257853_f970273c107d_e49d13dcd3b0/`
- Result:
  - Preserved 1366 detections.
  - Default p95: 1.863252, 1.794055, 2.113962, 1.950373, 1.806151 ms.
  - Opt-in p95: 1.822885, 1.768533, 1.893098, 1.819760, 1.992236 ms.
- Decision:
  - Reject. Middle repeats improved, but the tail remained and the improvement was not strong enough to keep extra branch code.

## V311 diagnostic - cell stats regular-copy toggle

- Status: diagnostic env sweep; no source change.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v311-cellstats-regular-copy/20260708T182151Z_e6f8e2257853_2a44d13275f8_465c9e432090/`
- Result:
  - Preserved 1366 detections.
  - `FASTEDGE_CELL_STATS_REGULAR_COPY=0` did not improve p95 and sometimes worsened mask p95.
- Decision:
  - Keep the current default. The mask-prep path uses `tile_size=32, cell_size=16`, so this toggle is not a useful win here.

## V310 rejected - scan-shape retest after V308

- Status: rejected env sweep; no source change.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v310-v308-scan-shape/20260708T182112Z_e6f8e2257853_2a44d13275f8_465c9e432090/`
- Result:
  - All cases preserved 1366 detections.
  - Default scan-all p95: 1.767276, 1.774716, 1.768965 ms.
  - `FASTEDGE_DIRECT_SLAB_BITSET_SCAN_ALL_ROWS=0` p95: 1.873221, 1.807130, 1.843317 ms.
  - `FASTEDGE_DIRECT_SLAB_BITSET_NONZERO_ROW_SCAN=1` was worse: 2.142881, 2.221954, 2.134075 ms.
- Decision:
  - Reject. V308 did not change the conclusion: keep scan-all on and nonzero-row scan off.

## V309 rejected - failed-local max7 fine cap

- Status: rejected env sweep; no source change.
- CM5 artifacts:
  - Forward:
    - `metrics/cm5-fastedge-runs-v309-failed-max-fine/20260708T181942Z_e6f8e2257853_2a44d13275f8_465c9e432090/`
  - Reverse:
    - `metrics/cm5-fastedge-runs-v309-failed-max7-reverse/20260708T182003Z_e6f8e2257853_2a44d13275f8_465c9e432090/`
- Result:
  - Max7 preserved 1366; max6/max5 dropped to 1365.
  - Reverse max7 p95: 1.916159, 1.994017, 1.866718, 1.776987, 2.481282 ms.
  - Reverse default8 p95: 1.849689, 1.822639, 1.842927, 1.970061, 1.960409 ms.
- Decision:
  - Reject. Max7 preserved count but did not improve p95/tail stability; keep max8.

## V308 accepted - raise planned/bitset hybrid cutoff to 48

- Status: accepted and baked into the default regular detector path.
- Code shape:
  - Changed fast env `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` from `32` to `48`.
  - This routes bands with up to 48 active cells through the planned direct-run emitter instead of the bitset fill/scan path.
- Why:
  - V307 profiling still showed `emit_trace_cc_runs` p95 around 1.20 ms, with publish/row emit and slab fill as the main remaining emit buckets.
  - A post-V307 retune showed cutoff 48 preserved 1366 and was more stable than 64/96 in reverse order.
- CM5 artifacts:
  - Forward sweep:
    - `metrics/cm5-fastedge-runs-v308-hybrid-retune-post-v307/20260708T181707Z_e6f8e2257853_12667e3c290c_6db313df9a91/`
  - Reverse sweep:
    - `metrics/cm5-fastedge-runs-v308-hybrid-retune-post-v307-reverse/20260708T181732Z_e6f8e2257853_12667e3c290c_6db313df9a91/`
  - Profile A/B:
    - `metrics/cm5-fastedge-runs-v308-hybrid48-profile/20260708T181807Z_e6f8e2257853_12667e3c290c_6db313df9a91/`
  - Baked default:
    - `metrics/cm5-fastedge-runs-v308-baked-hybrid48/20260708T181924Z_e6f8e2257853_2a44d13275f8_465c9e432090/`
- Result:
  - All accepted cutoff48 runs preserved 1366 detections.
  - Forward cutoff48 p95: 1.790197, 1.813851, 1.779536 ms.
  - Reverse cutoff48 p95: 1.837262, 1.929835, 1.825880, 1.834691, 1.771122 ms.
  - Profile A/B:
    - Default32 `emit_trace_cc_runs` p95: 1.109624 ms.
    - Cutoff48 `emit_trace_cc_runs` p95: 1.022056 ms.
    - Default32 `trace_publish` p95: 0.817010 ms.
    - Cutoff48 `trace_publish` p95: 0.712140 ms.
  - Baked default p95:
    - 1.861942, 1.867765, 1.803559, 1.952295, 1.934133 ms.
- Decision:
  - Keep. It is a modest but real emit-path simplification and preserves 1366 detections.

## V307 accepted - cap failed-local variants at 8

- Status: accepted and baked into the default regular detector path.
- Code shape:
  - Changed the fast env default `FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS` from `64` to `8`.
  - This keeps failed-local enabled, but caps the selected local/split/edge-refine variant work earlier.
- Why:
  - Failed-local is required for the current 1366 total:
    - Disabling failed-local dropped to 1332 detections.
    - Disabling split variants dropped to 1339.
    - Disabling transforms dropped to 1364.
    - Disabling edge refine dropped to 1365.
  - Variant caps below 8 lost detections, but max8 preserved all 1366 in both forward and reverse checks.
- CM5 artifacts:
  - Failed-local component sweep:
    - `metrics/cm5-fastedge-runs-v306-failed-local-sweep/20260708T181139Z_e6f8e2257853_2fd82316cd0b_3ad18637d187/`
  - Tighten sweep:
    - `metrics/cm5-fastedge-runs-v307-failed-local-tighten/20260708T181221Z_e6f8e2257853_2fd82316cd0b_3ad18637d187/`
  - Reverse proof:
    - `metrics/cm5-fastedge-runs-v307-failed-max8-reverse/20260708T181257Z_e6f8e2257853_2fd82316cd0b_3ad18637d187/`
  - Baked default:
    - `metrics/cm5-fastedge-runs-v307-baked-failed-max8/20260708T181410Z_e6f8e2257853_12667e3c290c_6db313df9a91/`
- Result:
  - All accepted max8 cases preserved 1366 detections.
  - Tighten sweep max8 p95:
    - 1.817706, 1.759983, 1.755484 ms.
  - Reverse max8 p95:
    - 1.848313, 1.829208, 2.010209, 1.844529, 2.025150 ms.
  - Reverse default p95:
    - 3.114928, 2.152787, 1.911487, 2.119854, 1.915617 ms.
  - Baked default p95:
    - 2.185028, 1.910708, 1.846990, 1.752047, 1.760207 ms.
- Decision:
  - Keep. It preserves the required 1366 detections while bounding failed-local work; one baked repeat still had a tail, but reverse proof showed the cap reduces the worst default tail risk.

## V306 rejected/diagnostic - failed-local component sweep

- Status: diagnostic env sweep; no source change.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v306-failed-local-sweep/20260708T181139Z_e6f8e2257853_2fd82316cd0b_3ad18637d187/`
- Result:
  - Default preserved 1366.
  - `FASTEDGE_LIVE_FAILED_QUAD_LOCAL_SEARCH=0` dropped to 1332.
  - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_VARIANTS=0` dropped to 1339.
  - `FASTEDGE_LIVE_FAILED_QUAD_LOCAL_TRANSFORMS_ENABLED=0` dropped to 1364.
  - `FASTEDGE_LIVE_FAILED_QUAD_EDGE_REFINE=0` dropped to 1365.
  - `FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS=32` and `=16` preserved 1366 but did not clearly improve p95.
- Decision:
  - Do not disable failed-local pieces. They recover real detections in this baseline.

## V305 rejected - non-profile planned executor split

- Status: rejected code probe; code removed.
- Code shape:
  - Added a separate non-profile planned row execution loop to avoid `config.profile_emit` branches in normal detector runs.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v305-planned-nonprofile-exec/20260708T180904Z_e6f8e2257853_c18a13f45a2d_368af93d4540/`
- Result:
  - All cases preserved 1366 detections.
  - Default32 p95: 1.851619, 1.846279, 1.814693, 1.761844, 1.841290 ms.
  - All-planned combo p95: 1.982351, 1.992592, 2.171292, 1.871423, 1.830460 ms.
- Decision:
  - Reject. The duplicated loop did not produce a robust p95 win and increased code complexity.

## V304 rejected - planned op by-reference iteration

- Status: rejected code probe; code removed.
- Code shape:
  - Changed planned row execution from `plan.iter().copied()` to matching planned ops by reference.
- CM5 artifacts:
  - Initial:
    - `metrics/cm5-fastedge-runs-v304-planned-byref/20260708T180625Z_e6f8e2257853_2e7a5432b5ee_af1a44689189/`
  - Verify:
    - `metrics/cm5-fastedge-runs-v304-planned-byref-verify/20260708T180649Z_e6f8e2257853_2e7a5432b5ee_af1a44689189/`
- Result:
  - All cases preserved 1366 detections.
  - Initial default32 looked promising: 1.785977, 1.770919, 1.910470, 1.788239, 1.762012 ms.
  - Verify did not hold: 1.914670, 1.841417, 2.107500, 1.832196, 1.762293 ms.
- Decision:
  - Reject. No stable p95 win.

## V303 rejected - planned/bitset hybrid retune

- Status: rejected env sweep; no source change.
- Code shape:
  - Retested `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` after V301 made the planned route cheaper.
- CM5 artifacts:
  - Forward:
    - `metrics/cm5-fastedge-runs-v303-hybrid-retune/20260708T180401Z_e6f8e2257853_2fd82316cd0b_3ad18637d187/`
  - Reverse:
    - `metrics/cm5-fastedge-runs-v303-hybrid-retune-reverse/20260708T180434Z_e6f8e2257853_2fd82316cd0b_3ad18637d187/`
- Result:
  - All cases preserved 1366 detections.
  - All-planned was the best forward cluster: 1.817015, 1.866124, 1.823020 ms.
  - Reverse did not prove enough separation from default: all-planned p95 1.977102, 1.908848, 1.843604, 1.885489, 1.829265 ms.
- Decision:
  - Reject. Keep hybrid cutoff 32 for now.

## V302 rejected - planned all-full fast path

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V302_PLANNED_ALL_FULL_FASTPATH=1`.
  - For planned bands containing only full-cell spans, skipped grayscale row slicing and bitmask reader setup and replayed only full-span run pushes.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v302-planned-all-full-fastpath/20260708T175933Z_e6f8e2257853_edad38b056f9_e403043841a3/`
- Result:
  - All cases preserved 1366 detections.
  - V301 default p95: 1.766283, 1.846725, 2.142445, 2.013974, 2.064886 ms.
  - V302 opt-in p95: 1.950647, 1.797208, 1.772296, 2.400837, 1.785685 ms.
- Decision:
  - Reject. The opt-in had a worse tail and no stable median gain.

## V301 accepted - preclassified planned single-cell emits

- Status: accepted and baked into the default regular detector path.
- Code shape:
  - Replaced the generic planned `Single { x0, x1, cutoff }` op with preclassified `Single16`, `Single8`, and `SingleMarker` ops.
  - Classification now happens once while building the per-band planned emit list instead of rechecking span/row-width branches for every row.
  - The temporary `FASTEDGE_V301_PLANNED_PRECLASSIFY_SINGLE` opt-in flag was removed after baking.
- Why:
  - V299/V300 profiling and subagent review both pointed at planned row emit as real work inside `emit_trace_cc_runs`, especially for the `active_cells <= 32` route.
  - The old planned row loop repeated invariant checks (`span == 16`, single8 eligibility, row-end checks) for each row/op.
- CM5 artifacts:
  - A/B:
    - `metrics/cm5-fastedge-runs-v301-planned-preclassify-single/20260708T175533Z_e6f8e2257853_62ec9814b4c8_bfb33cc9d4fb/`
  - Baked default:
    - `metrics/cm5-fastedge-runs-v301-baked-default/20260708T175726Z_e6f8e2257853_2fd82316cd0b_3ad18637d187/`
- Result:
  - All cases preserved 1366 detections.
  - Paired A/B p95:
    - V301-off default: 1.915251, 2.140339, 1.794005, 1.995398, 1.805845 ms.
    - V301 opt-in: 1.869218, 1.868296, 1.754411, 1.778259, 1.814389 ms.
  - Baked default p95:
    - 1.828872, 1.836669, 1.803388, 1.785585, 1.934283 ms.
- Decision:
  - Keep. It removes repeated row-time branching in the planned emitter, preserved detections, and showed a paired median p95 improvement.

## V300 rejected - defer slab row slice and default scan loop probes

- Status: rejected; code removed.
- Code shape:
  - Tried deferring `row_word_start`/`row_words` setup in the slab bitset single-cell path until `bits != 0`.
  - Also tested temporary `FASTEDGE_V300_DEFAULT_SCAN_LOOP=1` and `FASTEDGE_V299_SCAN_FULL_WORD_FASTPATH=1` scanner probes.
- CM5 artifacts:
  - `metrics/cm5-fastedge-runs-v300-defer-and-scan/20260708T175047Z_e6f8e2257853_3f5cbf62fa52_bbc5f70b9a0f/`
  - `metrics/cm5-fastedge-runs-v300-baked-default/20260708T175247Z_e6f8e2257853_2daa5258d8e6_6beecb9f898e/`
  - `metrics/cm5-fastedge-runs-v300-baked-default-verify/20260708T175303Z_e6f8e2257853_2daa5258d8e6_6beecb9f898e/`
- Result:
  - All cases preserved 1366 detections.
  - Defer-only looked plausible in the first A/B but did not reproduce cleanly once baked/verified.
  - The default scan loop and full-word scan variants did not beat noise and sometimes worsened tails.
- Decision:
  - Reject. No robust p95 win.

## V299 rejected - bitset scan-shape and full-word scanner probes

- Status: rejected env/code probes; code removed.
- Code shape:
  - Retested existing bitset scan-shape envs on the V298 baseline.
  - Added temporary `FASTEDGE_V299_SCAN_FULL_WORD_FASTPATH=1` to push full `u64` scan words as one run instead of using the generic trailing-zero loop.
- CM5 artifacts:
  - Scan-shape sweep:
    - `metrics/cm5-fastedge-runs-v299-bitset-scan-shape/20260708T174504Z_e6f8e2257853_f2f844ac5077_a10efea97a06/`
  - Full-word fast path:
    - `metrics/cm5-fastedge-runs-v299-scan-full-word-fastpath/20260708T174808Z_e6f8e2257853_92276ff8c73a_b98c9ad68fd9/`
  - Profile:
    - `metrics/cm5-fastedge-runs-v299-baked-profile/20260708T174310Z_e6f8e2257853_f2f844ac5077_a10efea97a06/`
- Result:
  - All cases preserved 1366 detections.
  - Scan-shape variants were noise-level; `SCAN_ALL_ROWS=0` had one fast repeat but worse tails.
  - Full-word fast path p95: 1.939635, 1.783650, 2.142169 ms versus paired default 2.096987, 2.068720, 1.790844 ms.
  - Profile attribution showed `emit_trace_cc_runs` p95 1.086222 ms, with publish row emit/cell fill larger than the pure bitset scan slice.
- Decision:
  - Reject. The scan-only work is not the main remaining cost and did not provide a stable detector-level win.

## V298 accepted - direct grouped active-cell append

- Status: accepted and baked into the default regular detector path.
- Code shape:
  - The streaming labeler now allows direct `select_append` into `active_cells_out` even when partial-cell grouping is enabled, as long as stream support filtering is off and min-dark filtering is off.
  - Grouping is applied to only the newly appended output range, preserving active-cell order and grouping semantics while avoiding the scratch select + copy-to-output path.
  - The temporary `FASTEDGE_V298_DIRECT_GROUP_APPEND` opt-in flag was removed after baking.
- Why:
  - V297/V296 profiling still showed selection and row emit as part of the publish side. The old grouped path selected into scratch, grouped there, then copied active cells to output for downstream emit/diagnostics.
  - This removes one scratch/copy path without changing selected cells, grouping, or emitted runs.
- CM5 artifacts:
  - Forward A/B:
    - `metrics/cm5-fastedge-runs-v298-direct-group-append/20260708T173918Z_e6f8e2257853_75017b4b8049_63c4b835b790/`
  - Reverse A/B:
    - `metrics/cm5-fastedge-runs-v298-direct-group-append-reverse/20260708T173934Z_e6f8e2257853_75017b4b8049_63c4b835b790/`
  - Profile A/B:
    - `metrics/cm5-fastedge-runs-v298-direct-group-append-profile/20260708T174014Z_e6f8e2257853_75017b4b8049_63c4b835b790/`
  - Baked default:
    - `metrics/cm5-fastedge-runs-v298-baked-default/20260708T174209Z_e6f8e2257853_f2f844ac5077_a10efea97a06/`
- Result:
  - All cases preserved 1366 detections.
  - Forward A/B detect wall p95:
    - V297 default: 1.909847, 1.820164, 1.836417 ms.
    - V298 opt-in: 1.788983, 1.782537, 2.009601 ms.
  - Reverse A/B detect wall p95:
    - V298 opt-in: 1.886318, 1.843528, 1.898927, 1.784296, 1.777886, 2.091925, 1.842703 ms.
    - V297 default: 1.808177, 2.099781, 1.792055, 1.926439, 1.928715, 2.062472, 2.217146 ms.
  - Profile A/B showed similar publish substage timings, with lower `mask_prep`/`decode_post` p95 in that run. Treat this as a modest/noisy detector-level win, not a large stage-local win.
  - Baked default detect wall p95:
    - 1.772355, 2.072823, 1.753473, 1.990113, 1.822689 ms.
- Decision:
  - Keep. The reverse-proof median was better, detections stayed stable, and the change removes a redundant scratch/copy path with low complexity.

## V297 accepted - scratch-backed planned row emit ops

- Status: accepted and baked into the default regular detector path.
- Code shape:
  - Added `planned_row_emit_ops` to `ThresholdActiveCellBandEntryRunLabelScratch`.
  - `emit_threshold_active_cell_planned_row_run_entries` now clears/reuses that scratch vector instead of allocating a fresh local plan vector for every planned band.
  - The temporary `FASTEDGE_V297_PLANNED_SCRATCH` opt-in flag was removed after baking.
- Why:
  - Fresh V296 profile after V295 still showed planned/slab-vec low-bucket work:
    - `trace_emit_planned_bands` p95: 32.600.
    - `trace_emit_planned_active_cells` p95: 696.100.
    - `trace_emit_planned_row_runs` p95: 5323.650.
  - Reusing the plan buffer removes repeated small per-band allocations without changing emitted runs or row-label behavior.
- CM5 artifacts:
  - Forward A/B:
    - `metrics/cm5-fastedge-runs-v297-planned-scratch/20260708T173418Z_e6f8e2257853_e0d3cf5678b8_0b21c48dae3e/`
  - Reverse A/B:
    - `metrics/cm5-fastedge-runs-v297-planned-scratch-reverse/20260708T173436Z_e6f8e2257853_e0d3cf5678b8_0b21c48dae3e/`
  - Baked default:
    - `metrics/cm5-fastedge-runs-v297-baked-default/20260708T173634Z_e6f8e2257853_3dba69bcec90_e127183ccbd5/`
- Result:
  - All cases preserved 1366 detections.
  - Forward A/B detect wall p95:
    - V295 default: 1.983499, 1.801683, 2.296466 ms.
    - V297 opt-in: 1.986673, 1.764013, 1.841567 ms.
  - Reverse A/B detect wall p95:
    - V297 opt-in: 1.776198, 1.983813, 1.761631, 1.976694, 1.771227, 1.831622, 1.780740 ms.
    - V295 default: 2.143495, 1.854317, 1.789536, 2.065195, 2.098647, 1.972978, 1.790846 ms.
  - Baked default detect wall p95:
    - 2.161566, 1.809802, 1.768557, 1.781784, 2.240260 ms.
- Decision:
  - Keep. This is behavior-preserving scratch reuse with a clear reverse-proof median p95 improvement.

## V296 rejected - planned full-cell coalescing

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V296_PLANNED_FULL_COALESCE=1`.
  - In the planned row emitter, attempted to merge consecutive full-cell `Full` plan operations before replaying the plan for each row.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v296-planned-full-coalesce/20260708T173111Z_e6f8e2257853_e6b7cdf9fe5d_617fd95f6ad2/`
- Result:
  - All cases preserved 1366 detections.
  - Forward A/B detect wall p95:
    - V295 default: 1.795860, 1.833791, 1.787758 ms.
    - V296 opt-in: 1.790762, 1.907475, 1.809942 ms.
- Decision:
  - Reject and remove code. It did not improve the forward proof and added a branch to planned construction.

## V295 accepted - byte LUT for span-16 mask run expansion

- Status: accepted and baked into the default regular detector path.
- Code shape:
  - Replaced the hot mixed `u16` mask expansion loop in `push_bitmask16_component_run_entries` with a static 256-entry byte-run LUT.
  - The low and high bytes are emitted sequentially; the existing pending-run merge preserves runs that cross the byte boundary.
  - Zero and full 16-bit masks keep their existing fast exits.
  - The temporary `FASTEDGE_V295_BITMASK16_RUN_LUT` opt-in flag was removed after baking.
- Why:
  - Current profile still showed row emit as the publish-side hot bucket:
    - `trace_publish_top_row_emit` p95: 0.427759 ms.
    - `trace_publish_bottom_row_emit` p95: 0.314053 ms.
    - `trace_emit_single_bitmask16_rows` p95: 15088.800.
    - `trace_emit_raw_mixed_masks` p95: 12488.850.
  - The NEON threshold compare was already present, so the cheap target was mixed-mask run expansion/push overhead.
- CM5 artifacts:
  - Forward A/B:
    - `metrics/cm5-fastedge-runs-v295-bitmask16-run-lut/20260708T172258Z_e6f8e2257853_1e7064e37c65_48b482a2dc60/`
  - Reverse A/B:
    - `metrics/cm5-fastedge-runs-v295-bitmask16-run-lut-reverse/20260708T172320Z_e6f8e2257853_1e7064e37c65_48b482a2dc60/`
  - Baked default:
    - `metrics/cm5-fastedge-runs-v295-baked-default/20260708T172645Z_e6f8e2257853_43a99e579930_40287b3bb255/`
- Result:
  - All cases preserved 1366 detections.
  - Forward A/B detect wall p95:
    - Default: 2.029380, 2.124063, 1.774570 ms.
    - V295 opt-in: 1.774024, 1.831961, 1.827920 ms.
  - Reverse A/B detect wall p95:
    - V295 opt-in: 1.765674, 2.141726, 1.766463, 1.772992, 1.786085, 1.987691, 1.976686 ms.
    - Default: 2.069581, 1.782696, 1.961225, 1.841591, 2.126631, 1.845275, 1.774083 ms.
  - Baked default detect wall p95:
    - 1.792407, 1.962721, 1.815085, 1.839934, 2.048132 ms.
- Decision:
  - Keep. The reverse proof is modest but positive, preserves detections, and removes repeated bit-scanning work from the actual hot path with low complexity.

## V294 rejected - existing label/join switch sweep

- Status: rejected env-only sweep; no code kept.
- Tested:
  - `FASTEDGE_DIRECT_LABEL_RANGE_APPLY=1`
  - `FASTEDGE_DIRECT_DEFER_BOTTOM_LABEL_OFFSET=0`
  - `FASTEDGE_DIRECT_CLEAR_BOTTOM_WORKSPACE_AFTER_JOIN=1`
- CM5 artifacts:
  - `metrics/cm5-fastedge-runs-v294-label-range/20260708T171831Z_e6f8e2257853_94c0294dac62_0a29bbb83964/`
  - `metrics/cm5-fastedge-runs-v294-band-join-switches/20260708T171902Z_e6f8e2257853_94c0294dac62_0a29bbb83964/`
  - Current profile:
    - `metrics/cm5-fastedge-runs-v294-current-profile/20260708T171922Z_e6f8e2257853_94c0294dac62_0a29bbb83964/`
- Result:
  - All tested cases preserved 1366 detections.
  - Label-range and band-join switches did not produce stable detector-level p95 wins.
  - The profile showed row emit, not row label, is still the better target.
- Decision:
  - Reject as default changes. Keep the profile result as guidance for V295 and later emit work.

## V293 rejected - scratch-backed full-template buffer

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V293_SCRATCH_FULL_TEMPLATE=1`.
  - Reused full-template buffers from detector scratch instead of local per-call vectors.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v293-scratch-full-template/20260708T171804Z_e6f8e2257853_94c0294dac62_0a29bbb83964/`
- Result:
  - All cases preserved 1366 detections.
  - Scratch reuse did not improve detector p95 and was noise/slightly worse in the 3-repeat proof.
- Decision:
  - Reject and remove code. Full-template allocation churn is not a robust current bottleneck.

## V292 rejected - sparse full-template writes

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V292_SPARSE_FULL_TEMPLATE=1`.
  - Applied the full-cell template only to nonzero template words instead of all row words.
- CM5 artifacts:
  - Forward A/B:
    - `metrics/cm5-fastedge-runs-v292-sparse-full-template/20260708T171508Z_e6f8e2257853_604fb226e560_82aa0dd8d169/`
  - Reverse A/B:
    - `metrics/cm5-fastedge-runs-v292-sparse-full-template-reverse/20260708T171529Z_e6f8e2257853_604fb226e560_82aa0dd8d169/`
- Result:
  - All cases preserved 1366 detections.
  - Forward looked mildly positive, but the 7-repeat reverse proof was noise/slightly worse.
- Decision:
  - Reject and remove code. It did not survive ordering/noise proof.

## V291 rejected - lazy full-template scan

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V291_LAZY_FULL_TEMPLATE=1`.
  - Scanned `slab_row | full_template` instead of OR-writing the full-template into every slab row before scan.
  - Also hoisted slab gray-row validation out of inner row loops; the validation hoist remains because it is output-neutral and did not introduce a detector regression.
- CM5 artifacts:
  - Forward A/B:
    - `metrics/cm5-fastedge-runs-v291-lazy-full-template/20260708T171142Z_e6f8e2257853_1ffbf24aaaf0_fac8176236f5/`
  - Reverse A/B:
    - `metrics/cm5-fastedge-runs-v291-lazy-full-template-reverse/20260708T171238Z_e6f8e2257853_1ffbf24aaaf0_fac8176236f5/`
- Result:
  - All cases preserved 1366 detections.
  - Forward was promising, but reverse/interleaved proof reduced it to noise with p95 spikes.
- Decision:
  - Reject and remove lazy-template scan code. Keep only the validation hoist.

## V290 rejected - stack-backed full-cell template

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V290_STACK_FULL_TEMPLATE=1`.
  - Replaced V288's heap `Vec<u64>` full-cell template with a stack `[u64; 32]` template when the frame row fit.
  - Intended to remove the per-band template allocation while preserving the exact V288 bitset output.
- CM5 artifacts:
  - Forward A/B:
    - `metrics/cm5-fastedge-runs-v290-stack-template/20260708T165700Z_e6f8e2257853_fab1815f6e21_8db94f907e15/`
  - Reverse A/B:
    - `metrics/cm5-fastedge-runs-v290-stack-template-reverse/20260708T165716Z_e6f8e2257853_fab1815f6e21_8db94f907e15/`
- Result:
  - All cases preserved 1366 detections.
  - Forward A/B detect wall p95:
    - V288 default: 1.986672, 1.828879, 1.855726 ms.
    - V290 opt-in: 1.759259, 1.960384, 1.776570 ms.
  - Reverse A/B detect wall p95:
    - V290 opt-in: 1.810839, 1.898361, 1.791269 ms.
    - V288 default: 1.775167, 2.231061, 1.787703 ms.
- Decision:
  - Reject and remove code. It preserved detections but did not survive reverse proof as a stable detector-level win.
  - The full-template allocation is not the next meaningful bottleneck.

## V289 rejected - narrow bitset slab for 33-64 active-cell bands

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V289_NARROW_SLAB=1`.
  - For non-dirty bitset slab bands with 33-64 active cells, computed the active x word span and stored/scanned only that word window.
  - Added base-aware slab write helpers so scan output stayed in absolute x coordinates.
  - Intent was to reduce slab clear/fill/scan width for the profiled 33-64 active-cell bucket.
- CM5 artifacts:
  - Forward A/B:
    - `metrics/cm5-fastedge-runs-v289-narrow-slab/20260708T165227Z_e6f8e2257853_c3b2767fbfca_d7e127718030/`
  - Reverse A/B:
    - `metrics/cm5-fastedge-runs-v289-narrow-slab-reverse/20260708T165245Z_e6f8e2257853_c3b2767fbfca_d7e127718030/`
  - Interleaved A/B:
    - `metrics/cm5-fastedge-runs-v289-narrow-slab-interleaved/20260708T165304Z_e6f8e2257853_c3b2767fbfca_d7e127718030/`
- Result:
  - All cases preserved 1366 detections.
  - Forward A/B detect wall p95:
    - V288 default: 1.970577, 1.847238, 1.768225 ms.
    - V289 opt-in: 1.797227, 1.797058, 1.782921 ms.
  - Reverse A/B detect wall p95:
    - V289 opt-in: 1.802245, 1.783993, 1.958765 ms.
    - V288 default: 1.808740, 1.778069, 1.783201 ms.
  - Interleaved detect wall p95:
    - V289: 1.854260, 1.791036, 1.897303 ms.
    - Base: 1.817313, 1.880834, 1.886344 ms.
- Decision:
  - Reject and remove code. The forward run looked promising, but reverse/interleaved proof showed no stable detector-level win.
  - The implementation added base-indexing complexity without a robust speed payoff.

## V288 accepted - full-cell template fill for bitset slab emitter

- Status: accepted and baked into the default regular detector path.
- Code shape:
  - In the bitset slab emitter, full active cells now build one per-band word template.
  - After partial-cell writes, the template is ORed into each slab row once.
  - This replaces the old default behavior of calling `set_slab_bit_range` for every full cell on every row.
  - Dirty-scan mode keeps the older direct full-cell fill path; the accepted default path does not enable dirty scan.
  - The temporary `FASTEDGE_V288_FULL_TEMPLATE` opt-in flag was removed after baking.
- Why:
  - V287 showed the p95 emit problem is still medium-band bitset work, but full cells were a safe local repeated-work target:
    - `trace_emit_full_cells` p95: 220.000.
    - `trace_emit_dispatch_full` p95: 220.000.
  - This does not reduce emitted row-run volume; it reduces repeated full-span writes before the same bitset scan.
- CM5 artifacts:
  - Forward A/B:
    - `metrics/cm5-fastedge-runs-v288-full-template/20260708T164359Z_e6f8e2257853_b29bdbef0195_6d75e3e2c4f4/`
  - Reverse A/B:
    - `metrics/cm5-fastedge-runs-v288-full-template-reverse/20260708T164423Z_e6f8e2257853_b29bdbef0195_6d75e3e2c4f4/`
  - Interleaved A/B:
    - `metrics/cm5-fastedge-runs-v288-full-template-interleaved/20260708T164447Z_e6f8e2257853_b29bdbef0195_6d75e3e2c4f4/`
  - Baked default:
    - `metrics/cm5-fastedge-runs-v288-baked-default/20260708T164630Z_e6f8e2257853_9cea35f8be8d_3e069b09a32e/`
  - Baked profile:
    - `metrics/cm5-fastedge-runs-v288-profile/20260708T164650Z_e6f8e2257853_9cea35f8be8d_3e069b09a32e/`
- Result:
  - All V288 cases preserved 1366 detections.
  - Forward A/B detect wall p95:
    - V284/default: 2.135816, 1.793268, 2.005101 ms.
    - V288 opt-in: 1.776317, 1.779347, 1.795255 ms.
  - Reverse A/B detect wall p95:
    - V288 opt-in: 2.049062, 1.769189, 1.781677 ms.
    - V284/default: 1.817002, 2.042549, 1.819233 ms.
  - Interleaved detect wall p95:
    - V288: 1.858939, 1.776841, 1.898570 ms.
    - Base: 1.933759, 2.119256, 2.027142 ms.
  - Baked default detect wall p95:
    - 1.889089, 1.854037, 1.818366 ms.
  - Baked profile:
    - 1366 detections.
    - Profile-timer detect p95: 2.074071 ms.
    - `emit_trace_cc_runs` p95: 1.207679 ms.
    - `trace_slab_cell_fill` p95: 0.318445 ms.
    - `trace_slab_scan` p95: 0.115607 ms.
    - Row-run volume unchanged, as expected:
      - `trace_emit_row_runs` p95: 9615.150.
      - 33-64 bucket p95: 1689.200 active cells, 7613.450 row runs.
- Next:
  - Continue attacking 33-64 active-cell bitset bands.
  - The next bigger candidate is base-aware/narrow slab storage for active x word windows, but it needs careful OR helper changes and off-by-one proof.

## V287 diagnostic accepted - emit active-cell bucket attribution

- Status: accepted diagnostic instrumentation; no speed-path default change baked.
- Code shape:
  - Extended `ThresholdActiveCellBandRunEmitProfile` with explicit planned-emitter totals and active-cell-count buckets:
    - planned bands / active cells / row runs,
    - 0-32, 33-64, 65-96, 97-128, 129+ band buckets with band count / active cells / emitted row runs.
  - Added the new counters to per-frame timing CSV output and `*_work_stats.csv`.
  - Counters are populated only through the existing `profile_emit` path.
- CM5 diagnostic artifact:
  - `metrics/cm5-fastedge-runs-v287-emit-buckets/20260708T163001Z_e6f8e2257853_5de99c3285f0_9def7962439a/`
  - Command:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v287_emit_buckets:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1' --repeats 1 --threads 2 --out metrics/cm5-fastedge-runs-v287-emit-buckets --baseline-csv none`
  - Result:
    - 1366 detections.
    - Profile-timer detect p95: 1.877408 ms.
    - Emit p95: 1.059230 ms.
    - `trace_emit_row_runs` p95: 9615.150.
    - Planned/0-32 bucket p95: 696.100 active cells, 5323.650 row runs.
    - Bitset 33-64 bucket p95: 1689.200 active cells, 7613.450 row runs.
    - 65-96 bucket p95: 31.050 active cells, 116.550 row runs.
    - 97+ buckets were zero at p95.
- Interpretation:
  - The p95 emit problem is not giant 100+ active-cell bands. It is mostly medium 33-64 active-cell bitset bands plus the already accepted 0-32 planned bands.
  - V286's lesson still holds: routing work between emitters does not help unless total row-run volume or per-row work actually drops.
- Rejected speed probes from this pass:
  - Validate-once inside bitset emitter:
    - Tried hoisting gray-row length validation out of hot loops.
    - Artifact: `metrics/cm5-fastedge-runs-v287-validate-once/20260708T163343Z_e6f8e2257853_4c9177fc6551_467ba3a67b77/`
    - p95: 1.815454, 2.170291, 2.201089 ms; all 1366.
    - Rejected and removed.
  - Active-word-range bitset scan:
    - Temporary `FASTEDGE_DIRECT_SLAB_BITSET_ACTIVE_WORD_RANGE_SCAN=1`.
    - Artifacts:
      - `metrics/cm5-fastedge-runs-v287-active-word-range/20260708T163556Z_e6f8e2257853_348e5b148978_a483f8ebbeaf/`
      - `metrics/cm5-fastedge-runs-v287-active-word-range-reverse/20260708T163612Z_e6f8e2257853_348e5b148978_a483f8ebbeaf/`
    - Mixed tiny gains/losses; not robust. Rejected and removed.
  - Split-band retune:
    - Tested split 1/2/3/4.
    - Artifacts:
      - `metrics/cm5-fastedge-runs-v287-split-bands/20260708T163813Z_e6f8e2257853_5de99c3285f0_9def7962439a/`
      - `metrics/cm5-fastedge-runs-v287-split1-proof/20260708T163832Z_e6f8e2257853_5de99c3285f0_9def7962439a/`
    - Split4 was clearly bad; split1 did not survive reverse proof. No default change.
  - Grouping retunes:
    - Tested `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX` 0/1/2/4/8 and disabling same-cutoff grouping.
    - Artifacts:
      - `metrics/cm5-fastedge-runs-v287-group-sweep/20260708T163851Z_e6f8e2257853_5de99c3285f0_9def7962439a/`
      - `metrics/cm5-fastedge-runs-v287-group1-proof/20260708T163912Z_e6f8e2257853_5de99c3285f0_9def7962439a/`
      - `metrics/cm5-fastedge-runs-v287-group1-forward/20260708T163928Z_e6f8e2257853_5de99c3285f0_9def7962439a/`
      - `metrics/cm5-fastedge-runs-v287-group-disable/20260708T163946Z_e6f8e2257853_5de99c3285f0_9def7962439a/`
    - Group1 looked good in reverse proof but failed forward-order proof. No default change.
- Next:
  - Use the new bucket counters to attack medium 33-64 active-cell bands directly.
  - Avoid more emitter-routing probes unless they reduce emitted row-run volume or measurable row work.

## V286 rejected - shape-gated large-band planned emitter

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V286_PLANNED_LARGE_MAX_ACTIVE_CELLS` and `FASTEDGE_V286_PLANNED_LARGE_MIN_SIMPLE_PCT`.
  - Routed only large bands above the V284 small-band cutoff through the planned row emitter when they were plan-friendly by a cheap shape predicate:
    - capped active-cell count,
    - minimum percentage of full cells or adjacent same-cutoff 16-wide groups.
  - Intent was to reduce large-band bitset slab writes/dirty bookkeeping/scan without doing a blind hybrid cutoff retune.
- CM5 command shapes:
  - Forward matrix:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v284_default:' --case 'v286_large64_simple50:FASTEDGE_V286_PLANNED_LARGE_MAX_ACTIVE_CELLS=64,FASTEDGE_V286_PLANNED_LARGE_MIN_SIMPLE_PCT=50' --case 'v286_large96_simple50:FASTEDGE_V286_PLANNED_LARGE_MAX_ACTIVE_CELLS=96,FASTEDGE_V286_PLANNED_LARGE_MIN_SIMPLE_PCT=50' --case 'v286_large128_simple70:FASTEDGE_V286_PLANNED_LARGE_MAX_ACTIVE_CELLS=128,FASTEDGE_V286_PLANNED_LARGE_MIN_SIMPLE_PCT=70' --repeats 3 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v286-planned-large-shape --allow-fail`
  - Profile:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v284_profile:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --case 'v286_profile_128_70:FASTEDGE_V286_PLANNED_LARGE_MAX_ACTIVE_CELLS=128,FASTEDGE_V286_PLANNED_LARGE_MIN_SIMPLE_PCT=70,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v286-profile-planned-large-shape --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v286-planned-large-shape/20260708T162135Z_e6f8e2257853_0d4e7f5c53ac_80acccd6f322/`
    - `metrics/cm5-fastedge-runs-v286-profile-planned-large-shape/20260708T162206Z_e6f8e2257853_0d4e7f5c53ac_80acccd6f322/`
  - All cases preserved 1366 detections.
  - Forward detect wall p95 medians:
    - V284 default: 1.802169 ms.
    - V286 large64/simple50: 1.967834 ms.
    - V286 large96/simple50: 1.919539 ms.
    - V286 large128/simple70: 1.807838 ms.
  - Profile work counters showed the large128/simple70 predicate did route real work:
    - bitset active-cell p95: 1809.600 -> 1557.350.
    - bitset row-run p95: 8161.900 -> 6806.400.
    - total emitted row-run p95 stayed 9615.150.
  - Profile detect wall p95:
    - V284 profile: 1.876696 ms.
    - V286 large128/simple70 profile: 1.909271 ms.
- Decision:
  - Reject and remove code. Moving selected large-band work from bitset to planned row emit reduces bitset counters but does not reduce total row-run volume or timing.
  - Next work should attribute active-cell contribution to emitted/dead run volume before trying another routing/pruning rule.

## V285 rejected - reusable planned emit scratch

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V285_REUSE_PLANNED_EMIT=1`.
  - Reused a scratch `Vec<PlannedActiveCellRowEmit>` for V284 planned small-band emission instead of allocating a fresh plan vector per band.
  - No intended behavior change: same active cells, grouping, row order, run emission, and downstream label/decode path.
- CM5 command shapes:
  - Forward:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v284_default:' --case 'v285_reuse_planned_emit:FASTEDGE_V285_REUSE_PLANNED_EMIT=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v285-reuse-planned-emit --allow-fail`
  - Reverse:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v285_reuse_planned_emit:FASTEDGE_V285_REUSE_PLANNED_EMIT=1' --case 'v284_default:' --repeats 7 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v285-reuse-planned-emit-reverse --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v285-reuse-planned-emit/20260708T161737Z_e6f8e2257853_b215c3c5a9c2_2a7a0e30c762/`
    - `metrics/cm5-fastedge-runs-v285-reuse-planned-emit-reverse/20260708T161757Z_e6f8e2257853_b215c3c5a9c2_2a7a0e30c762/`
  - All cases preserved 1366 detections.
  - Forward detect wall p95 medians:
    - V284 default: 1.940986 ms.
    - V285 scratch reuse: 1.840775 ms.
  - Reverse detect wall p95 medians:
    - V285 scratch reuse: 1.927226 ms.
    - V284 default: 1.813898 ms.
- Decision:
  - Reject and remove code. The forward win did not survive reverse-order proof.
  - Continue with structural routing/active-cell-volume work rather than plan-storage micro-optimizations.

## V284 accepted - planned row emitter for small active-cell bands

- Status: accepted and baked into the default regular detector path.
- Code shape:
  - Added `PlannedActiveCellRowEmit` and `emit_threshold_active_cell_planned_row_run_entries`.
  - For the regular no-support-filter path, bands that previously routed to the small-band vector-slab emitter now:
    - classify/group active cells once per band,
    - emit each row directly from that compact plan,
    - keep row run order, pending-merge behavior, row offsets, and downstream row labeling semantics intact.
  - Large bands still route through the existing bitset slab emitter.
  - The old vector-slab emitter remains for support-filter/explicit slab-emitter modes, but no V284 env flag remains in source.
- Why:
  - V281-V283 showed tiny hot-loop shaves were not stable.
  - Detail profiling and Lorentz's read-only review both pointed at `trace_slab_cell_fill`/cell-major slab bucket work as the real target.
  - This removes `slab_rows` bucket writes/drain for the small-band default route without repeating classification per row.
- CM5 command shapes:
  - Forward opt-in proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v284_planned_row_emit:FASTEDGE_V284_PLANNED_ROW_EMIT=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v284-planned-row-emit --allow-fail`
  - Reverse opt-in proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v284_planned_row_emit:FASTEDGE_V284_PLANNED_ROW_EMIT=1' --case 'v265_default:' --repeats 7 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v284-planned-row-emit-reverse --allow-fail`
  - Baked default proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v284_baked_default:' --repeats 7 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v284-baked-default --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v284-planned-row-emit/20260708T160947Z_e6f8e2257853_12b0d9dbdd13_b92c61f92d10/`
    - `metrics/cm5-fastedge-runs-v284-planned-row-emit-reverse/20260708T161022Z_e6f8e2257853_12b0d9dbdd13_b92c61f92d10/`
    - `metrics/cm5-fastedge-runs-v284-baked-default/20260708T161223Z_e6f8e2257853_b03241a74651_ab8615ba4a24/`
  - All cases preserved 1366 detections.
  - Forward opt-in detect wall p95 medians:
    - default: 1.812570 ms.
    - V284 planned row emit: 1.766453 ms.
  - Reverse opt-in detect wall p95 medians:
    - V284 planned row emit: 1.787513 ms.
    - default: 1.912677 ms.
  - Baked default detect wall p95s:
    - 1.874718, 1.884803, 1.867361, 2.013670, 1.848684, 1.783819, 1.777461 ms.
    - median: 1.867361 ms.
- Decision:
  - Keep V284 as the default small-band emit path.
  - This is a real structural win, but not the final 1.5 ms target. Next work should attack the remaining large-band bitset slab and/or active-cell volume, not resurrect V281-V283 micro-branches.

## V283 rejected - precomputed dirty-word bounds

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V283_PRECOMPUTED_DIRTY_WORDS=1`.
  - Precomputed dirty word start/end per active cell for full, grouped, single16, and single8 bitset slab writes, avoiding repeated `x / 64` dirty-bound math inside row loops.
  - Also tested combined with V282 precomputed slab writes.
- CM5 command shapes:
  - Forward:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v283_precomputed_dirty:FASTEDGE_V283_PRECOMPUTED_DIRTY_WORDS=1' --case 'v283_dirty_plus_writes:FASTEDGE_V282_PRECOMPUTED_SLAB_WRITES=1,FASTEDGE_V283_PRECOMPUTED_DIRTY_WORDS=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v283-precomputed-dirty-words --allow-fail`
  - Reverse combo proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v283_dirty_plus_writes:FASTEDGE_V282_PRECOMPUTED_SLAB_WRITES=1,FASTEDGE_V283_PRECOMPUTED_DIRTY_WORDS=1' --case 'v265_default:' --repeats 7 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v283-dirty-plus-writes-reverse --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v283-precomputed-dirty-words/20260708T160232Z_e6f8e2257853_bb0f2748f380_2f0a07da8428/`
    - `metrics/cm5-fastedge-runs-v283-dirty-plus-writes-reverse/20260708T160259Z_e6f8e2257853_bb0f2748f380_2f0a07da8428/`
  - All cases preserved 1366 detections.
  - Forward detect wall p95 medians:
    - default: 1.848630 ms.
    - precomputed dirty only: 1.896339 ms.
    - dirty plus V282 writes: 1.788061 ms.
  - Reverse combo proof:
    - dirty plus V282 writes median: 1.953535 ms.
    - default median: 1.823023 ms.
- Decision:
  - Reject and remove code. Precomputed dirty bounds alone regressed; the combo's forward win did not survive reverse-order proof.

## V282 rejected - precomputed slab write coordinates

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V282_PRECOMPUTED_SLAB_WRITES=1`.
  - Precomputed slab word/bit coordinates per active cell and wrote directly to the flat bitset slab for grouped/single bitset paths.
  - Intent was to reduce repeated row-slice and `x / 64` write glue in `trace_slab_cell_fill_unaccounted`.
- CM5 command shapes:
  - Forward matrix:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v281_validate_once:FASTEDGE_V281_SLAB_VALIDATE_ONCE=1' --case 'v282_precomputed_writes:FASTEDGE_V282_PRECOMPUTED_SLAB_WRITES=1' --case 'v282_both:FASTEDGE_V281_SLAB_VALIDATE_ONCE=1,FASTEDGE_V282_PRECOMPUTED_SLAB_WRITES=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v282-precomputed-slab-writes --allow-fail`
  - Reverse proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v282_precomputed_writes:FASTEDGE_V282_PRECOMPUTED_SLAB_WRITES=1' --case 'v265_default:' --repeats 7 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v282-precomputed-slab-writes-reverse --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v282-precomputed-slab-writes/20260708T155857Z_e6f8e2257853_7f80e8274a42_423c00505074/`
    - `metrics/cm5-fastedge-runs-v282-precomputed-slab-writes-reverse/20260708T155943Z_e6f8e2257853_7f80e8274a42_423c00505074/`
  - All cases preserved 1366 detections.
  - Forward detect wall p95 medians:
    - default: 2.041442 ms.
    - V282 precomputed writes: 1.778737 ms.
    - V282 plus V281: 1.798734 ms.
  - Reverse proof:
    - V282 median: 1.870841 ms.
    - default median: 1.827839 ms.
- Decision:
  - Reject and remove code. The forward emit-stage signal did not survive reverse-order proof.

## V281 rejected - bitset slab validate-once

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V281_SLAB_VALIDATE_ONCE=1`.
  - Moved the bitset slab gray-buffer validation to a single upfront `validate_slab_gray_rows` check and skipped the repeated per-row gray length check in grouped/single bitset loops.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v281_validate_once:FASTEDGE_V281_SLAB_VALIDATE_ONCE=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v281-slab-validate-once --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v281-slab-validate-once/20260708T155524Z_e6f8e2257853_2931fa15301f_5d61575e02b1/`
  - Both cases preserved 1366 detections.
  - Forward detect wall p95 median:
    - default: 1.843542 ms.
    - V281 validate-once: 1.815712 ms.
  - Detail profile showed only tiny shape changes and distorted absolute timings:
    - `metrics/cm5-fastedge-runs-v281-detail-profile/20260708T155600Z_e6f8e2257853_2931fa15301f_5d61575e02b1/`
- Decision:
  - Reject and remove code. The signal was small and later V282/V283 reverse-order probes showed this class of hot-loop branch/check changes was not stable enough to promote.

## V280 rejected - V265 vector-slab row cap/drain retune

- Status: rejected env sweep.
- Code shape:
  - No source change.
  - Retest vector-slab row drain and reserve knobs under the V265 source/defaults:
    - `FASTEDGE_DIRECT_SLAB_BULK_DRAIN_ROWS=0`
    - `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=4/16/32/64/128`
  - Intent was to check whether V265's bitset-routing/write changes made older vector-slab row storage decisions stale.
- CM5 command shapes:
  - Sweep:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v280_no_bulk_drain:FASTEDGE_DIRECT_SLAB_BULK_DRAIN_ROWS=0' --case 'v280_cap4:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=4' --case 'v280_cap16:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=16' --case 'v280_cap32:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32' --case 'v280_cap64:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=64' --case 'v280_cap128:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=128' --repeats 3 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v280-v265-row-cap-drain --allow-fail`
  - Reverse no-bulk proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v280_no_bulk_drain:FASTEDGE_DIRECT_SLAB_BULK_DRAIN_ROWS=0' --case 'v265_default:' --repeats 7 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v280-no-bulk-drain-reverse --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v280-v265-row-cap-drain/20260708T154922Z_e6f8e2257853_b7d64eed0e40_2b040d0a075e/`
    - `metrics/cm5-fastedge-runs-v280-no-bulk-drain-reverse/20260708T154955Z_e6f8e2257853_b7d64eed0e40_2b040d0a075e/`
  - All cases preserved 1366 detections.
  - Sweep detect wall p95 medians:
    - default: 1.917160 ms.
    - no bulk drain: 1.747005 ms.
    - cap4: 1.938468 ms.
    - cap16: 2.174988 ms.
    - cap32: 1.918796 ms.
    - cap64: 1.876751 ms.
    - cap128: 1.807288 ms.
  - Reverse no-bulk proof:
    - no bulk drain median 1.990874 ms.
    - default median 1.856636 ms.
- Decision:
  - Reject. The no-bulk forward win did not survive reverse-order proof; row cap variants were not compelling enough to verify.
  - Keep `FASTEDGE_DIRECT_SLAB_BULK_DRAIN_ROWS=1` and `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=8`.

## V279 rejected - V265 slab backend routing retune

- Status: rejected env sweep.
- Code shape:
  - No source change.
  - Retest `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` after V264/V265 made bitset slab writes cheaper.
  - Current default is `32`: bands with active cells at or below the cutoff use the vector-slab emitter; larger bands use the bitset slab emitter.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default32:' --case 'v279_bitset_all:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --case 'v279_hybrid8:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=8' --case 'v279_hybrid16:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=16' --case 'v279_hybrid24:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=24' --case 'v279_hybrid48:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=48' --case 'v279_hybrid64:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=64' --repeats 3 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v279-v265-routing-sweep --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v279-v265-routing-sweep/20260708T154812Z_e6f8e2257853_b7d64eed0e40_2b040d0a075e/`
  - All cases preserved 1366 detections.
  - Detect wall p95 medians:
    - default32: 1.812941 ms.
    - bitset all: 1.922767 ms.
    - hybrid8: 1.810597 ms.
    - hybrid16: 1.881800 ms.
    - hybrid24: 1.937697 ms.
    - hybrid48: 1.924923 ms.
    - hybrid64: 1.890470 ms.
- Decision:
  - Reject. `hybrid8` was only a noise-level tie with default32, while other cutoffs regressed. Keep `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32`.

## V278 rejected - current mask-prep env sweep

- Status: rejected env sweep.
- Code shape:
  - No source change.
  - Retest current V265-source mask-prep/cell16 env knobs:
    - `FASTEDGE_CELL16_STATS_HOT4=0`
    - `FASTEDGE_CELL16_APPROX_MEAN=0`
    - `FASTEDGE_CELL_STATS_REGULAR_COPY=0`
    - `FASTEDGE_DIRECT_NATIVE_PREPARE=0`
    - `FASTEDGE_PAIR_CELL16=0`
    - `FASTEDGE_QUAD_CELL16=0`
  - Intent was to check whether any older mask-prep default had become stale under the current detector stack.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v278_no_hot4:FASTEDGE_CELL16_STATS_HOT4=0' --case 'v278_no_approx_mean:FASTEDGE_CELL16_APPROX_MEAN=0' --case 'v278_no_regular_copy:FASTEDGE_CELL_STATS_REGULAR_COPY=0' --case 'v278_no_native_prepare:FASTEDGE_DIRECT_NATIVE_PREPARE=0' --case 'v278_no_pair_cell16:FASTEDGE_PAIR_CELL16=0' --case 'v278_no_quad_cell16:FASTEDGE_QUAD_CELL16=0' --repeats 3 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v278-mask-prep-current-sweep --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v278-mask-prep-current-sweep/20260708T154627Z_e6f8e2257853_b7d64eed0e40_2b040d0a075e/`
  - All cases preserved 1366 detections.
  - Detect wall p95 medians:
    - default: 1.755695 ms.
    - no hot4: 1.814197 ms.
    - no approx mean: 1.849031 ms.
    - no regular copy: 1.853265 ms.
    - no native prepare: 1.818497 ms.
    - no pair cell16: 1.777986 ms.
    - no quad cell16: 1.853627 ms.
  - Mask p95 medians:
    - default: 0.368679 ms.
    - no hot4: 0.396545 ms.
    - no approx mean: 0.404271 ms.
    - no regular copy: 0.372850 ms.
    - no native prepare: 0.399751 ms.
    - no pair cell16: 0.390093 ms.
    - no quad cell16: 0.390214 ms.
- Decision:
  - Reject. The current default remains the best of this mask-prep sweep.

## V277 rejected - prechecked grouped active-cell reader

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V277_GROUPED_PRECHECKED=1`.
  - Cached the grouped reader's aarch64 NEON load eligibility in `GroupedActiveCellBitsSpec`, preserving the stronger odd-group load requirement: `x0 + ceil(count / 2) * 16 <= row.len()`.
  - Added a slab-bitset-only prechecked grouped reader that avoided repeated row-length/slice/spec checks for rows after the first grouped row.
  - Kept the existing per-row gray bounds check in the bitset emitter, so invalid-frame behavior was unchanged.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v277_grouped_prechecked:FASTEDGE_V277_GROUPED_PRECHECKED=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v277-grouped-prechecked --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v277-grouped-prechecked/20260708T154325Z_e6f8e2257853_da418dd6db9d_43d635013dc5/`
  - Both cases preserved 1366 detections.
  - `v265_default` detect wall p95 median 1.777478 ms.
  - `v277_grouped_prechecked` median 1.859748 ms.
- Decision:
  - Reject and remove code. The prechecked grouped reader preserved output but regressed p95 in the forward proof, so no reverse run was needed.

## V276 rejected - branch-split incremented single-row offsets

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V276_INCREMENT_SINGLE_OFFSETS=1`.
  - Split the single-partial-cell slab bitset fill loop into an outer env branch so the candidate path could carry `row_base` and `row_word_start` forward without paying a per-row env check.
  - V275 remained off for this test, so this isolated the single-loop offset arithmetic idea.
- CM5 command shapes:
  - Forward proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v276_increment_single_offsets:FASTEDGE_V276_INCREMENT_SINGLE_OFFSETS=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v276-increment-single-offsets --allow-fail`
  - Reverse proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v276_increment_single_offsets:FASTEDGE_V276_INCREMENT_SINGLE_OFFSETS=1' --case 'v265_default:' --repeats 7 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v276-increment-single-offsets-reverse --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v276-increment-single-offsets/20260708T153553Z_e6f8e2257853_8b0019544588_6f6a16927715/`
    - `metrics/cm5-fastedge-runs-v276-increment-single-offsets-reverse/20260708T153613Z_e6f8e2257853_8b0019544588_6f6a16927715/`
  - Both cases preserved 1366 detections.
  - Forward median p95:
    - default 1.917444 ms.
    - V276 1.849760 ms.
  - Reverse median p95:
    - V276 2.050363 ms.
    - default 1.968484 ms.
- Decision:
  - Reject and remove code. The forward signal did not survive reverse-order proof.

## V275 rejected - increment grouped/single row offsets

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V275_INCREMENT_OFFSETS=1`.
  - In grouped and single slab bitset fill loops, carried `row_base` and `row_word_start` forward instead of recomputing `y.saturating_mul(width)` and `row_index.saturating_mul(words_per_row)` every row.
  - This version used per-row env-guarded selection and was followed by V276's branch-split single-loop test.
- CM5 command shapes:
  - Forward proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v275_increment_offsets:FASTEDGE_V275_INCREMENT_OFFSETS=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v275-increment-offsets --allow-fail`
  - Reverse proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v275_increment_offsets:FASTEDGE_V275_INCREMENT_OFFSETS=1' --case 'v265_default:' --repeats 7 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v275-increment-offsets-reverse --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v275-increment-offsets/20260708T153221Z_e6f8e2257853_aa926d060071_ec58259447bb/`
    - `metrics/cm5-fastedge-runs-v275-increment-offsets-reverse/20260708T153243Z_e6f8e2257853_aa926d060071_ec58259447bb/`
  - Both cases preserved 1366 detections.
  - Forward median p95:
    - default 2.049802 ms.
    - V275 1.881359 ms.
  - Reverse median p95:
    - V275 1.815341 ms.
    - default 1.794947 ms.
- Decision:
  - Reject and remove code. The forward signal did not survive reverse-order proof; branch overhead and noise make this unsafe to promote.

## V274 rejected - direct gray read for single16 bitmask

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V274_SINGLE16_GRAY_DIRECT=1`.
  - Added a flat-gray single16 reader for the bitset slab emitter's hot single-16 path, avoiding row-slice-relative addressing while keeping the same NEON load/compare/movemask operation.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v274_single16_gray_direct:FASTEDGE_V274_SINGLE16_GRAY_DIRECT=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v274-single16-gray-direct --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v274-single16-gray-direct/20260708T152849Z_e6f8e2257853_14a2c908b3b6_9646590a239b/`
  - Both cases preserved 1366 detections.
  - `v265_default` detect wall p95 median 1.912284 ms.
  - `v274_single16_gray_direct` median 1.909656 ms.
  - Candidate repeats had worse high tails, including p95s at 2.257524 and 2.353480 ms.
- Decision:
  - Reject and remove code. The median was flat and the tails got worse.

## V273 rejected - compact CC runs to row spans

- Status: rejected env probe.
- Code shape:
  - No source change.
  - Retest existing `FASTEDGE_COMPACT_CC_RUNS_TO_ROW_SPANS=1` with `FASTEDGE_COMPACT_CC_RUNS_TO_ROW_SPANS_MAX_AREA_X1000=1200` on current V265 source.
  - Intent was to reduce later current-run volume while keeping hull/boundary sources enabled.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v273_compact_cc_row_spans:FASTEDGE_COMPACT_CC_RUNS_TO_ROW_SPANS=1,FASTEDGE_COMPACT_CC_RUNS_TO_ROW_SPANS_MAX_AREA_X1000=1200' --repeats 5 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v273-compact-cc-row-spans --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v273-compact-cc-row-spans/20260708T152247Z_e6f8e2257853_bb75e97221af_a185e4e226d9/`
  - Both cases preserved 1366 detections.
  - `v265_default` detect wall p95 median 1.823929 ms.
  - `v273_compact_cc_row_spans` median 2.091010 ms.
- Decision:
  - Reject. Compacting to row spans widened/reshaped downstream work enough to regress p95 despite preserving detections.

## V272 rejected - contained trace ROI prune

- Status: rejected env probe.
- Code shape:
  - No source change.
  - Retest existing `FASTEDGE_LIVE_TRACE_ROI_CONTAINED_PRUNE=1` on current V265 source.
  - Intent was to prune child ROIs fully covered by parent ROIs and reduce repeated hull/boundary/decode work.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v272_roi_contained_prune:FASTEDGE_LIVE_TRACE_ROI_CONTAINED_PRUNE=1' --repeats 5 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v272-roi-contained-prune --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v272-roi-contained-prune/20260708T152225Z_e6f8e2257853_bb75e97221af_a185e4e226d9/`
  - Both cases preserved 1366 detections.
  - Average trace ROI count dropped from 21.936 to 21.038.
  - `v265_default` detect wall p95 median 1.823192 ms.
  - `v272_roi_contained_prune` median 1.994456 ms.
- Decision:
  - Reject. The ROI count reduction did not translate into p95 improvement; downstream stages got noisier.

## V271 rejected - exact component runs retest

- Status: rejected env probe.
- Code shape:
  - No source change.
  - Retest existing `FASTEDGE_DIRECT_EXACT_COMPONENT_RUNS=1` after V264/V265 changed the emit bitset write shape.
  - Intent was to bypass an intermediate sparse rowspan exact-runs path and see if current V265 makes direct exact component runs viable.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v271_exact_component_runs:FASTEDGE_DIRECT_EXACT_COMPONENT_RUNS=1' --repeats 5 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v271-exact-component-runs --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v271-exact-component-runs/20260708T152205Z_e6f8e2257853_bb75e97221af_a185e4e226d9/`
  - Both cases preserved 1366 detections.
  - `v265_default` detect wall p95 median 1.809766 ms.
  - `v271_exact_component_runs` median 2.004811 ms.
- Decision:
  - Reject. The direct exact component path preserved output but did not reduce the current p95.

## V270 rejected - specialize full-cell slab span writes

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Added temporary `FASTEDGE_V270_FULL_SPAN_SPECIALIZED=1`.
  - Routed full-cell slab bit writes through a narrow helper for 16/32/48/64-bit spans, falling back to the existing generic range setter for other spans.
  - Intended behavior was identical bit output with less generic range-writer overhead.
- CM5 command shapes:
  - Initial direct patch sanity:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v270_full_span_specialized:' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v270-full-span-specialized --allow-fail`
  - Proper env-gated A/B:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v270_full_span_specialized:FASTEDGE_V270_FULL_SPAN_SPECIALIZED=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v270-full-span-specialized-ab --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v270-full-span-specialized/20260708T152001Z_e6f8e2257853_f9558ca6a6ad_9c02cfe407a5/`
    - `metrics/cm5-fastedge-runs-v270-full-span-specialized-ab/20260708T152141Z_e6f8e2257853_bb75e97221af_a185e4e226d9/`
  - Both cases preserved 1366 detections.
  - Proper A/B:
    - `v265_default` detect wall p95 median 2.003159 ms.
    - `v270_full_span_specialized` median 1.976111 ms.
    - The candidate had worse tails/spikes and higher mask p95 in several repeats.
- Decision:
  - Reject and remove code. The tiny median movement was not convincing and did not attack the dominant partial/grouped fill cost.

## V269 rejected - bitset dirty/nonzero scan retest

- Status: rejected env probe.
- Code shape:
  - No source change.
  - Retested existing scan-shape knobs after V264/V265:
    - `FASTEDGE_DIRECT_SLAB_BITSET_DIRTY_SCAN=1,FASTEDGE_DIRECT_SLAB_BITSET_SCAN_ALL_ROWS=0`
    - `FASTEDGE_DIRECT_SLAB_BITSET_NONZERO_ROWS=1,FASTEDGE_DIRECT_SLAB_BITSET_SCAN_ALL_ROWS=0`
    - both together.
  - Intent was to avoid scanning blank slab rows/words.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v269_dirty_scan:FASTEDGE_DIRECT_SLAB_BITSET_DIRTY_SCAN=1,FASTEDGE_DIRECT_SLAB_BITSET_SCAN_ALL_ROWS=0' --case 'v269_nonzero_rows:FASTEDGE_DIRECT_SLAB_BITSET_NONZERO_ROWS=1,FASTEDGE_DIRECT_SLAB_BITSET_SCAN_ALL_ROWS=0' --case 'v269_dirty_nonzero:FASTEDGE_DIRECT_SLAB_BITSET_DIRTY_SCAN=1,FASTEDGE_DIRECT_SLAB_BITSET_NONZERO_ROWS=1,FASTEDGE_DIRECT_SLAB_BITSET_SCAN_ALL_ROWS=0' --repeats 3 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v269-bitset-scan-shape --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v269-bitset-scan-shape/20260708T151753Z_e6f8e2257853_b7d64eed0e40_2b040d0a075e/`
  - All cases preserved 1366 detections.
  - `v265_default` detect wall p95 median 1.788938 ms.
  - Dirty scan median 1.896088 ms.
  - Nonzero rows median 1.877636 ms.
  - Dirty+nonzero median 1.876258 ms.
- Decision:
  - Reject. V268 row-detail profiling already showed slab scan is much smaller than fill; this retest confirms scan-shape bookkeeping costs more than it saves.

## V268 rejected - skip run/trace mask pixel counts

- Status: rejected env probe.
- Code shape:
  - No source change.
  - Retest existing `FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1` and `FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1` after V264/V265.
  - Intent was to skip mask-pixel accounting that appeared likely to be reporting-only.
- CM5 command shapes:
  - Forward sweep:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v268_skip_run_counts:FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1' --case 'v268_skip_trace_counts:FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1' --case 'v268_skip_both_counts:FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1,FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v268-skip-counts-current --allow-fail`
  - Reverse trace-only sanity:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v268_skip_trace_counts:FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1' --case 'v265_default:' --repeats 7 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v268-skip-trace-counts-reverse --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v268-skip-counts-current/20260708T151640Z_e6f8e2257853_b7d64eed0e40_2b040d0a075e/`
    - `metrics/cm5-fastedge-runs-v268-skip-trace-counts-reverse/20260708T152352Z_e6f8e2257853_b7d64eed0e40_a185e4e226d9/`
  - All cases preserved 1366 detections.
  - Forward sweep median detect wall p95:
    - default 1.966130 ms.
    - skip run counts 2.073791 ms.
    - skip trace counts 1.791699 ms.
    - skip both 1.865254 ms.
  - Reverse trace-only sanity:
    - `v268_skip_trace_counts` median 1.903651 ms.
    - `v265_default` median 1.817867 ms.
- Decision:
  - Reject. Trace-only looked promising in forward order but failed reverse-order proof; run-count and both-count variants were not convincing.

## V267 rejected - span16 zero precheck on current V265 source

- Status: rejected env probe.
- Code shape:
  - No source change.
  - Retest existing `FASTEDGE_V207_SPAN16_ZERO_PRECHECK=1` after V264/V265 changed the bitset write shape.
  - Intent was to skip some NEON bitmask reads for the many single-16 zero masks observed in V261 profiling.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v267_span16_zero_precheck:FASTEDGE_V207_SPAN16_ZERO_PRECHECK=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v267-span16-zero-precheck --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v267-span16-zero-precheck/20260708T151216Z_e6f8e2257853_b7d64eed0e40_2b040d0a075e/`
  - Both cases preserved 1366 detections.
  - `v265_default` detect wall p95 median 1.789908 ms.
  - `v267_span16_zero_precheck` median 1.837355 ms.
- Decision:
  - Reject. The scalar precheck still costs more than it saves in the current emitter.

## V266 rejected - prevalidate bitset slab gray rows

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Add `FASTEDGE_V266_PREVALIDATE_SLAB_GRAY=1`.
  - When enabled, validate the full bitset slab gray row range once with `validate_slab_gray_rows`, then skip the repeated `row_base + width > gray.len()` checks inside grouped and single-cell fill loops.
  - For valid detector frames this should be output-identical; invalid frame errors would occur earlier.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_default:' --case 'v266_prevalidate_slab_gray:FASTEDGE_V266_PREVALIDATE_SLAB_GRAY=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v266-prevalidate-slab-gray --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v266-prevalidate-slab-gray/20260708T150958Z_e6f8e2257853_a3fee2f2c6bb_c5ed7e4a9bf1/`
  - Both cases preserved 1366 detections.
  - `v265_default` detect wall p95 median 1.768404 ms.
  - `v266_prevalidate_slab_gray` median 1.868569 ms.
- Decision:
  - Reject. The branch/validation change did not help and regressed p95 in this proof.

## V265 accepted - specialize grouped slab bitset writes

- Status: accepted; baked into the normal grouped bitset emit path with no env flag.
- Code shape:
  - Add `or_slab_group_bits16(row_words, x0, bits, bit_count)` for grouped 16/32/48/64-bit writes.
  - Route grouped bitset rows in `emit_threshold_active_cell_slab_bitset_run_entries` through the grouped helper.
  - Keep the generic `or_slab_bits` fallback for unexpected bit widths.
- Why this path:
  - Extends the V264 single-16 write specialization to grouped rows.
  - V261 profiling showed grouped rows are numerous: p95 about 7489 `trace_emit_grouped_mask_rows`.
- Local validation:
  - `cargo fmt --check`
  - `cargo check -p eidos-mask --features neon,rayon`
  - `cargo check -p eidos-aruco --features neon,rayon`
- CM5 command shapes:
  - Forward paired proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v264_default:' --case 'v265_fast_group_bits:FASTEDGE_V265_SLAB_FAST_GROUP_BITS=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v265-fast-group-bits --allow-fail`
  - Reverse-order paired proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_fast_group_bits:FASTEDGE_V265_SLAB_FAST_GROUP_BITS=1' --case 'v264_default:' --repeats 7 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v265-fast-group-bits-reverse --allow-fail`
  - Final baked-default sanity:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v265_baked_default:' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v265-baked-default --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v265-fast-group-bits/20260708T150530Z_e6f8e2257853_519ef3a3edfd_15eb85331b59/`
    - `metrics/cm5-fastedge-runs-v265-fast-group-bits-reverse/20260708T150551Z_e6f8e2257853_519ef3a3edfd_15eb85331b59/`
    - `metrics/cm5-fastedge-runs-v265-baked-default/20260708T150746Z_e6f8e2257853_b7d64eed0e40_2b040d0a075e/`
  - All cases preserved 1366 detections.
  - Forward paired proof:
    - `v264_default` detect wall p95 median 2.136352 ms.
    - `v265_fast_group_bits` median 1.794827 ms.
  - Reverse paired proof:
    - `v265_fast_group_bits` detect wall p95 median 1.907015 ms.
    - `v264_default` median 1.933795 ms.
  - Final baked-default sanity:
    - `v265_baked_default` detect wall p95 median 1.827713 ms.
- Decision:
  - Promote. The reverse paired proof is a small win, the forward proof is larger, and the change is output-identical bit writing.
  - This is not enough for the 1.5 ms goal; continue with bitset slab fill-loop cleanup.

## V264 accepted - specialize single-16 slab bitset writes

- Status: accepted; baked into the normal emit path with no env flag.
- Code shape:
  - Add `or_slab_bits16(row_words, x0, bits)` for the hot single-16 bitset emitter path.
  - Replace the generic `or_slab_bits(row_words, x0, bits, 16)` call in `emit_threshold_active_cell_slab_bitset_run_entries`.
  - This keeps the same output contract but avoids generic `bit_count` clamping/masking and uses the only overflow condition the 16-bit write can need.
- Why this path:
  - V261 deep profiling showed emit time is dominated by slab cell fill, not row scanning:
    - `trace_slab_cell_fill` p95 1.598110 ms under diagnostic timers.
    - `trace_slab_scan` p95 0.117018 ms.
    - p95 work stats included about 15089 `trace_emit_single_bitmask16_rows`, so the single-16 write path is worth shaving.
- Local validation:
  - `cargo fmt --check`
  - `cargo check -p eidos-mask --features neon,rayon`
  - `cargo check -p eidos-aruco --features neon,rayon`
- CM5 command shapes:
  - Forward paired proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v252_default:' --case 'v264_fast_bits16:FASTEDGE_V264_SLAB_FAST_BITS16=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v264-fast-bits16 --allow-fail`
  - Reverse-order paired proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v264_fast_bits16:FASTEDGE_V264_SLAB_FAST_BITS16=1' --case 'v252_default:' --repeats 7 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v264-fast-bits16-reverse --allow-fail`
  - Final baked-default sanity:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v264_baked_default:' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v264-baked-default --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v264-fast-bits16/20260708T145917Z_e6f8e2257853_5e619eaac55b_b4acea6ef526/`
    - `metrics/cm5-fastedge-runs-v264-fast-bits16-reverse/20260708T145942Z_e6f8e2257853_5e619eaac55b_b4acea6ef526/`
    - `metrics/cm5-fastedge-runs-v264-baked-default/20260708T150123Z_e6f8e2257853_f2ac48e5daf1_2cf5e3bffbaa/`
  - All cases preserved 1366 detections.
  - Forward paired proof:
    - `v252_default` detect wall p95 median 2.207278 ms.
    - `v264_fast_bits16` median 1.831477 ms.
  - Reverse paired proof:
    - `v264_fast_bits16` detect wall p95 median 1.830166 ms.
    - `v252_default` median 1.926701 ms.
  - Final baked-default sanity:
    - `v264_baked_default` detect wall p95 median 1.921042 ms.
- Decision:
  - Promote. The paired same-binary proofs show the specialized write path helps and does not change detections.
  - Keep watching end-to-end p95 variance; the final default-only sanity run is noisier than the paired A/B, but still preserves the output contract.

## V263 rejected - lower auto-group plus unrolled same-cutoff read

- Status: rejected env/default probe; default change reverted.
- Code shape:
  - Candidate default was `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4` plus `FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1`.
  - Intent was to reduce the hot emit fill-loop work after V261 profiling showed `trace_slab_cell_fill` dominates emit and same-cutoff grouped reads are common.
- CM5 command shapes:
  - Env-only sweep:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v252_default:' --case 'v263_group4:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4' --case 'v263_unroll:FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1' --case 'v263_group4_unroll:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4,FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1' --repeats 7 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v263-group4-verify --allow-fail`
  - Baked default proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v263_baked_default:' --case 'v252_old_group8_unroll0:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8,FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=0' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v263-baked-default --allow-fail`
  - New-binary isolate:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v263_group8_unroll0:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8,FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=0' --case 'v263_group8_unroll1:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8,FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1' --case 'v263_group4_unroll1:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4,FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1' --repeats 5 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v263-unroll-isolate-newbin --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v263-group4-verify/20260708T145348Z_e6f8e2257853_4d6bd5d7a96b_798e1c067ec9/`
    - `metrics/cm5-fastedge-runs-v263-baked-default/20260708T145547Z_e6f8e2257853_6b7e2f004131_d2dd54f4ae8b/`
    - `metrics/cm5-fastedge-runs-v263-unroll-isolate-newbin/20260708T145617Z_e6f8e2257853_6b7e2f004131_d2dd54f4ae8b/`
  - All cases preserved 1366 detections.
  - Env-only seven-repeat sweep looked promising:
    - `v252_default` detect wall p95 median 1.807746 ms.
    - `v263_unroll` median 1.781856 ms.
    - `v263_group4_unroll` median 1.754466 ms.
  - Baked proof did not hold:
    - `v263_baked_default` median 1.984962 ms.
    - explicit old `group8/unroll0` median 1.870812 ms.
  - New-binary isolate confirmed rejection:
    - `group8/unroll0` median 1.769904 ms.
    - `group8/unroll1` median 1.844534 ms.
    - `group4/unroll1` median 1.805703 ms.
- Decision:
  - Reject. The env-only signal was run noise/binary-context sensitive, and the baked/default proof regressed.
  - Keep `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8` and leave `FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS` off by default.

## V260 rejected - reuse current hull DP contour scratch

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Start from current V252 defaults, after rejecting/removing V259.
  - Add reusable current-hull buffers to `roi_frontend_env::Scratch`:
    - `hull_row_span_chain_hull_dp_quad_gate`
    - `hull_row_span_chain_hull_dp_quads`
  - Add `FASTEDGE_V260_HULL_REUSE=1` to route the normal sequential current hull DP path through a field-split helper that reuses those buffers.
  - Keep the existing local-buffer helper for parallel hull calls, avoiding shared scratch across Rayon.
- Expected effect:
  - Preserve hull candidates exactly while avoiding per-call `HullRowSpanChainHullDpQuadGateCleanScratch::default()` and `Vec::with_capacity(roots.len())` allocation/churn in the steady `append_hull_dp_quads` stage.
- Local validation:
  - `cargo fmt --check`
  - `cargo check -p eidos-aruco --features neon,rayon`
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v252_default:' --case 'v260_hull_reuse:FASTEDGE_V260_HULL_REUSE=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v260-hull-reuse --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v260-hull-reuse/20260708T144649Z_e6f8e2257853_19c30af24da1_1c39f6a91556/`
  - Both cases preserved 1366 detections.
  - `v252_default` detect wall p95s: 1.741040, 1.762153, 1.799922, 1.846146, 1.783715 ms; median 1.783715 ms.
  - `v260_hull_reuse` detect wall p95s: 2.140810, 1.798271, 1.941081, 1.773115, 1.801925 ms; median 1.801925 ms.
  - `append_hull_dp_quads` p95 median improved only from about 0.145321 ms to 0.139283 ms.
- Decision:
  - Reject. The tiny hull-stage win did not transfer to full detector wall time, and the wall p95 median regressed.
  - Do not keep the scratch fields, helper, or flag branch.

## V259 rejected - skip dead source-classify and empty slab drain

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Start from current V252 defaults, with V256/V257 rejected code reverted and V258 only noted.
  - Add `FASTEDGE_V259_SKIP_QUAD_SOURCE_CLASSIFY=1`.
    - When source-shape filtering, variant-source stats, and decode-debug capture do not need source labels, skip `classify_live_quad_sources` and leave `roi_quad_sources` empty.
    - This changes only the diagnostic source-label side vector on normal timing runs; candidate feature output already treats missing source labels as `0`.
  - Add `FASTEDGE_V259_EMPTY_SLAB_DRAIN_SKIP=1`.
    - In the row-vector slab emitter, after exact emission/flush has produced `pre_filter_run_count == 0`, fill the covered `row_offsets` with the unchanged output run length and return before the normal bulk-drain loop.
- Expected effect:
  - Reduce `roi_quads` bookkeeping from the O(candidate quads x aux quads) source-classify pass.
  - Slightly reduce `emit_trace_cc_runs`/`trace_publish` on empty exact-emitted slabs without adding any mask prep or changing emitted runs.
- Local validation:
  - `cargo fmt --check`
  - `cargo check -p eidos-mask --features neon,rayon`
  - `cargo check -p eidos-aruco --features neon,rayon`
- CM5 command shapes:
  - Combined proof:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v252_default:' --case 'v259_skip_classify_empty_slab:FASTEDGE_V259_SKIP_QUAD_SOURCE_CLASSIFY=1,FASTEDGE_V259_EMPTY_SLAB_DRAIN_SKIP=1' --repeats 5 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v259-skip-classify-empty-slab --allow-fail`
  - Flag split:
    - `scripts/cm5-fastedge-run.sh --preset none --case 'v252_default:' --case 'v259_skip_classify:FASTEDGE_V259_SKIP_QUAD_SOURCE_CLASSIFY=1' --case 'v259_empty_slab:FASTEDGE_V259_EMPTY_SLAB_DRAIN_SKIP=1' --case 'v259_combo:FASTEDGE_V259_SKIP_QUAD_SOURCE_CLASSIFY=1,FASTEDGE_V259_EMPTY_SLAB_DRAIN_SKIP=1' --repeats 3 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v259-flag-split --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v259-skip-classify-empty-slab/20260708T144040Z_e6f8e2257853_d69e672d8852_786806d12559/`
    - `metrics/cm5-fastedge-runs-v259-flag-split/20260708T144119Z_e6f8e2257853_d69e672d8852_786806d12559/`
  - All V259 cases preserved 1366 detections.
  - Combined five-repeat proof looked mildly positive:
    - `v252_default` detect wall p95 median 1.777800 ms.
    - `v259_skip_classify_empty_slab` detect wall p95 median 1.748334 ms.
    - `roi_quads` median moved from about 0.191546 ms to 0.182511 ms.
  - Flag split did not hold:
    - `v252_default` detect wall p95 median 1.755739 ms.
    - `v259_skip_classify` detect wall p95 median 2.050201 ms.
    - `v259_empty_slab` detect wall p95 median 1.742160 ms.
    - `v259_combo` detect wall p95 median 1.820049 ms.
- Decision:
  - Reject. The source-classify skip and empty-slab drain skip are output-safe, but timing is not stable enough to promote.
  - Do not keep either opt-in branch.

## V258 rejected - hull/boundary late-stage ablation

- Status: rejected env probe.
- Code shape:
  - No source change.
  - Because the uploaded binary for this probe had V257 auto0 baked, every case explicitly set `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8` to represent the current V252/V257-reverted baseline.
  - Test whether the steady `append_hull_dp_quads` and `append_boundary_extrema_quads` costs can be removed or moved back to the old compact-run hull path.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v252_group8:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8' --case 'v258_no_hull:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8,FASTEDGE_APPEND_COMPONENT_HULL_DP_QUADS=0' --case 'v258_old_hull:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8,FASTEDGE_LIVE_APPEND_HULL_FROM_CURRENT=0' --case 'v258_no_boundary:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8,FASTEDGE_APPEND_COMPONENT_BOUNDARY_EXTREMA_QUADS=0' --case 'v258_no_hull_boundary:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8,FASTEDGE_APPEND_COMPONENT_HULL_DP_QUADS=0,FASTEDGE_APPEND_COMPONENT_BOUNDARY_EXTREMA_QUADS=0' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v258-hull-boundary-ablation --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v258-hull-boundary-ablation/20260708T143221Z_e6f8e2257853_4d6bd5d7a96b_5e5c7c1e79c9/`
  - `v252_group8`: 1366 detections, detect p95 2.099541 ms.
  - `v258_no_hull`: 1100 detections, rejected.
  - `v258_old_hull`: 1222 detections and 4.580348 ms p95, rejected.
  - `v258_no_boundary`: 1304 detections, rejected.
  - `v258_no_hull_boundary`: 0 detections, rejected.
- Decision:
  - Hull and boundary sources are not optional under the current detector contract.
  - Do not pursue blanket disabling; any late-stage work must make those sources cheaper or more selective while preserving their recovered tags.

## V257 rejected - disable active-cell auto grouping by default

- Status: rejected env/default probe; baked default reverted.
- Code shape:
  - Start from promoted `V252` defaults after rejecting and removing V256 stack-pending code.
  - Change `tools/fastedge-env/src/lib.rs` default `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX` from `8` to `0`.
  - This keeps same-cutoff adjacent grouping enabled, but disables the heterogenous active-cell auto-group probe inside the row-vector/bitset emitters.
- Why:
  - The active-cell emitter tail is still dominated by `emit_trace_cc_runs` / `trace_publish`.
  - Env-only V257 verification showed auto grouping off reduced the p95 tail without changing detections, likely by avoiding group-probe/control work that no longer pays for itself under the V252 routing baseline.
- CM5 env-only sweep:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v257-routing-sweep/20260708T142823Z_e6f8e2257853_4d6bd5d7a96b_3a978322f245/`
  - All tested cases preserved 1366 detections.
  - One-repeat p95:
    - `v252_default`: 2.131366 ms.
    - `v257_auto0`: 1.725874 ms.
    - `v257_hybrid16`: 1.765197 ms.
    - `v257_h24_auto4`: 1.757153 ms.
- CM5 env-only verification:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v257-routing-verify/20260708T142848Z_e6f8e2257853_4d6bd5d7a96b_3a978322f245/`
  - All cases preserved 1366 detections in all five repeats.
  - Five-repeat detect wall p95 values:
    - `v252_default`: 1.772617 / 1.810121 / 2.095685 / 2.242882 / 2.118023 ms; median 2.095685 ms.
    - `v257_auto0`: 1.772446 / 1.958518 / 1.804108 / 1.873895 / 1.758521 ms; median 1.804108 ms.
  - Five-repeat `emit_trace_cc_runs` p95 values:
    - `v252_default`: 0.940391 / 0.899077 / 1.162269 / 1.142588 / 1.112772 ms; median 1.112772 ms.
    - `v257_auto0`: 0.949383 / 1.063770 / 0.994411 / 1.061601 / 0.895298 ms; median 0.994411 ms.
  - Five-repeat `trace_publish` p95 values:
    - `v252_default`: 0.629315 / 0.606840 / 0.795573 / 0.817362 / 0.761369 ms; median 0.761369 ms.
    - `v257_auto0`: 0.617743 / 0.707415 / 0.674166 / 0.692771 / 0.560042 ms; median 0.674166 ms.
- Rebuilt baked proof:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v257-baked-auto0/20260708T143104Z_e6f8e2257853_ae52af149d60_5e5c7c1e79c9/`
  - All cases preserved 1366 detections in all five repeats.
  - Five-repeat detect wall p95 values:
    - `v257_baked_auto0`: 1.764064 / 1.767863 / 1.827541 / 1.883705 / 1.800160 ms; median 1.800160 ms.
    - `v252_explicit_group8`: 1.758759 / 1.752015 / 1.748525 / 1.850757 / 1.912649 ms; median 1.758759 ms.
- Decision:
  - Reject. The env-only verification looked promising, but the rebuilt proof reversed the result.
  - Keep `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8` as the default.

## V256 rejected - stack pending spans for vector-slab emit

- Status: rejected opt-in code probe; code removed.
- Code shape:
  - Start from promoted `V252` defaults after removing rejected row-evidence source probes.
  - Add `FASTEDGE_V256_STACK_SLAB_PENDING=1`.
  - In `emit_threshold_active_cell_slab_run_entries`, use a stack `[Option<(usize, usize)>; 64]` pending-span array when the emitted slab has at most 64 rows.
  - Preserve the existing scratch `Vec<Option<...>>` path for larger slabs and when the flag is off.
- Expected effect:
  - Remove hot-path scratch-vector clear/resize and dynamic pending storage from the default row-vector slab emitter without changing active cells, emitted runs, row offsets, labeling, or downstream decode.
- Validation so far:
  - `cargo fmt --check`
  - `cargo check -p eidos-mask --features neon,rayon`
  - `cargo check -p eidos-aruco --features neon,rayon`
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v252_default:' --case 'v256_stack_pending:FASTEDGE_V256_STACK_SLAB_PENDING=1' --repeats 3 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v256-stack-pending --allow-fail`
- Result:
  - CM5 artifact:
    - `metrics/cm5-fastedge-runs-v256-stack-pending/20260708T142700Z_e6f8e2257853_8bbeaf5231d5_3a978322f245/`
  - Preserved detections:
    - `v252_default`: 1366 in all three repeats.
    - `v256_stack_pending`: 1366 in all three repeats.
  - Three-repeat p95 values:
    - `v252_default` detect wall: 1.759531 / 1.756907 / 1.798348 ms; median 1.759531 ms.
    - `v256_stack_pending` detect wall: 2.139536 / 1.751403 / 1.848210 ms; median 1.848210 ms.
    - `v252_default` `emit_trace_cc_runs`: 0.916156 / 0.954834 / 0.957313 ms; median 0.954834 ms.
    - `v256_stack_pending` `emit_trace_cc_runs`: 1.166584 / 0.933647 / 0.994747 ms; median 0.994747 ms.
    - `v252_default` `trace_publish`: 0.600311 / 0.620096 / 0.636901 ms; median 0.620096 ms.
    - `v256_stack_pending` `trace_publish`: 0.711757 / 0.616206 / 0.632368 ms; median 0.632368 ms.
- Decision:
  - Reject. Stack pending is output-safe but does not reduce the row-vector slab tail; one repeat directly worsened `emit_trace_cc_runs` and `trace_publish`.
  - Do not pursue pending-storage placement as the next lever without stronger per-image evidence.

## V255 rejected - integrated NEON row-min-only evidence

- Status: rejected opt-in code probe.
- Code shape:
  - Start from V254.
  - Add `FASTEDGE_V255_ROW_MIN_ONLY=1` to request only `cell_row_mins`; `cell_row_maxs` is not produced or consumed.
  - Emit-side evidence can only skip rows where row min > cutoff. It no longer tries to emit full rows from row max <= cutoff.
- Expected effect:
  - Keep most empty-row skip benefit while avoiding per-row `vmaxvq` reductions and max sidecar stores in cell stats.
- Validation:
  - `cargo fmt`
  - `cargo check -p eidos-mask --features neon,rayon`
  - `cargo check -p eidos-aruco --features neon,rayon`
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v252_default:' --case 'v255_row_min_only:FASTEDGE_V253_ROW_EVIDENCE=1,FASTEDGE_V255_ROW_MIN_ONLY=1' --repeats 3 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v255-row-min-only --allow-fail`
- Result:
  - CM5 artifact:
    - `metrics/cm5-fastedge-runs-v255-row-min-only/20260708T141748Z_e6f8e2257853_4b8d919ed106_3a42907ab39a/`
  - Preserved detections exactly:
    - `v252_default`: 1366 in all three repeats.
    - `v255_row_min_only`: 1366 in all three repeats.
  - Three-repeat p95 values:
    - `v252_default` detect wall: 1.956150 / 1.859054 / 1.801477 ms; median 1.859054 ms.
    - `v255_row_min_only` detect wall: 1.874048 / 1.821830 / 2.121976 ms; median 1.874048 ms.
    - `v252_default` internal total: 1.940091 / 1.843976 / 1.773042 ms; median 1.843976 ms.
    - `v255_row_min_only` internal total: 1.858528 / 1.804443 / 2.102077 ms; median 1.858528 ms.
    - `v252_default` `mask_prep`: 0.395458 / 0.390890 / 0.384440 ms; median 0.390890 ms.
    - `v255_row_min_only` `mask_prep`: 0.434518 / 0.452349 / 0.442966 ms; median 0.442966 ms.
    - `v252_default` `mask_cell_stats`: 0.234650 / 0.253300 / 0.246050 ms; median 0.246050 ms.
    - `v255_row_min_only` `mask_cell_stats`: 0.279200 / 0.317750 / 0.297850 ms; median 0.297850 ms.
    - `v252_default` `emit_trace_cc_runs`: 1.095110 / 1.002205 / 0.968241 ms; median 1.002205 ms.
    - `v255_row_min_only` `emit_trace_cc_runs`: 0.960847 / 0.916434 / 1.126945 ms; median 0.960847 ms.
    - `v252_default` `trace_publish`: 0.698685 / 0.636449 / 0.646218 ms; median 0.646218 ms.
    - `v255_row_min_only` `trace_publish`: 0.616800 / 0.612083 / 0.746402 ms; median 0.616800 ms.
- Findings:
  - Row-min-only gets much closer: emit median p95 improves about 41 us and trace publish about 29 us.
  - Prep still rises about 52 us at median p95, so wall/internal medians are slightly worse.
- Decision:
  - Reject. Do not promote row-evidence sidecars.
  - Lesson: exact row evidence is semantically safe, but even min-only row reductions/stores in prep are too expensive for the amount of downstream emit work avoided.
  - Source cleanup: removed the row-evidence sidecar code/flags after the failed probes; keep only the measurements and lesson here.

## V254 rejected - integrated NEON active-cell row evidence

- Status: rejected opt-in code probe.
- Code shape:
  - Start from V253 behavior and keep `FASTEDGE_V253_ROW_EVIDENCE=1` as the opt-in flag.
  - Replace V253's separate row-min/max image pass on aarch64 with integrated row-evidence stores inside the existing NEON cell16 stats loops.
  - The normal no-evidence path still calls the prior NEON stats helpers.
- Expected effect:
  - Keep the V253 emit-side saving while removing most of the added `mask_cell_stats`/`mask_prep` cost.
- Validation:
  - `cargo fmt`
  - `cargo check -p eidos-mask --features neon,rayon`
  - `cargo check -p eidos-aruco --features neon,rayon`
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v252_default:' --case 'v254_row_evidence_integrated:FASTEDGE_V253_ROW_EVIDENCE=1' --repeats 3 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v254-row-evidence-integrated --allow-fail`
- Result:
  - CM5 artifact:
    - `metrics/cm5-fastedge-runs-v254-row-evidence-integrated/20260708T141337Z_e6f8e2257853_272cbcbe3027_4581e2040731/`
  - Preserved detections exactly:
    - `v252_default`: 1366 in all three repeats.
    - `v254_row_evidence_integrated`: 1366 in all three repeats.
  - Three-repeat p95 values:
    - `v252_default` detect wall: 1.771693 / 1.922038 / 1.821641 ms; median 1.821641 ms.
    - `v254_row_evidence_integrated` detect wall: 1.936351 / 1.902736 / 2.180198 ms; median 1.936351 ms.
    - `v252_default` `mask_prep`: 0.376398 / 0.411166 / 0.384247 ms; median 0.384247 ms.
    - `v254_row_evidence_integrated` `mask_prep`: 0.521027 / 0.524604 / 0.531782 ms; median 0.524604 ms.
    - `v252_default` `mask_cell_stats`: 0.221200 / 0.256750 / 0.224300 ms; median 0.224300 ms.
    - `v254_row_evidence_integrated` `mask_cell_stats`: 0.386750 / 0.360600 / 0.381200 ms; median 0.381200 ms.
    - `v252_default` `emit_trace_cc_runs`: 0.935178 / 1.012367 / 0.968598 ms; median 0.968598 ms.
    - `v254_row_evidence_integrated` `emit_trace_cc_runs`: 0.963588 / 0.953087 / 1.207884 ms; median 0.963588 ms.
- Findings:
  - Integrated row evidence removed about half of V253's sidecar prep penalty, but `mask_cell_stats` still rose about 157 us at median p95.
  - Emit median p95 was essentially flat, not enough to pay for prep.
- Decision:
  - Reject V254.
  - Next probe is V255 row-min-only evidence to keep empty-row skips while dropping per-row max reductions/stores.
  - Source cleanup: V254 source path was removed after V255 also failed.

## V253 rejected - active-cell row evidence sidecar separate pass

- Status: rejected opt-in code probe; superseded by V254 integrated NEON probe.
- Code shape:
  - Start from promoted `V252` defaults.
  - Add opt-in `FASTEDGE_V253_ROW_EVIDENCE=1`.
  - While preparing fastedge cell stats, optionally produce per-16x16-cell/per-row min/max sidecars (`cell_row_mins`, `cell_row_maxs`).
  - Thread those sidecars through the labeled rowrun range/two-range publish path.
  - In `emit_threshold_active_cell_slab_run_entries`, use row evidence only for exact decisions:
    - row min > cutoff: skip the 16-pixel row as empty.
    - row max <= cutoff: emit the 16-pixel row as full foreground.
    - mixed rows fall back to the existing bitmask read path.
  - Same-cutoff grouped rows use evidence only if every grouped cell row is exact empty/full; otherwise they fall back to the existing grouped bit read.
- Expected effect:
  - Preserve the exact CC/detection contract while reducing repeated pixel threshold reads in `emit_trace_cc_runs`.
  - This first probe computes row evidence as a separate pass after cell stats; if downstream wins but prep loses too much, the next target is folding evidence into the existing NEON cell-stats pass.
- Validation:
  - `cargo fmt`
  - `cargo check -p eidos-mask --features neon,rayon`
  - `cargo check -p eidos-aruco --features neon,rayon`
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v252_default:' --case 'v253_row_evidence:FASTEDGE_V253_ROW_EVIDENCE=1' --repeats 3 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v253-row-evidence --allow-fail`
- Result:
  - CM5 artifact:
    - `metrics/cm5-fastedge-runs-v253-row-evidence/20260708T140754Z_e6f8e2257853_2162a1b74ec0_52fb028170f0/`
  - Preserved detections exactly:
    - `v252_default`: 1366 in all three repeats.
    - `v253_row_evidence`: 1366 in all three repeats.
    - Detection set diff vs `v252_default_r01`: zero missing, zero extra, zero changed for all V253 repeats.
  - Three-repeat p95 values:
    - `v252_default` detect wall: 1.839616 / 1.800699 / 2.098458 ms; median 1.839616 ms.
    - `v253_row_evidence` detect wall: 2.090735 / 2.252105 / 2.017545 ms; median 2.090735 ms.
    - `v252_default` internal total: 1.826764 / 1.785806 / 1.998777 ms; median 1.826764 ms.
    - `v253_row_evidence` internal total: 2.075701 / 2.219662 / 1.999532 ms; median 2.075701 ms.
    - `v252_default` `mask_prep`: 0.395094 / 0.372472 / 0.411181 ms; median 0.395094 ms.
    - `v253_row_evidence` `mask_prep`: 0.649736 / 0.688857 / 0.656713 ms; median 0.656713 ms.
    - `v252_default` `mask_cell_stats`: 0.248900 / 0.218350 / 0.253750 ms; median 0.248900 ms.
    - `v253_row_evidence` `mask_cell_stats`: 0.498200 / 0.527600 / 0.489200 ms; median 0.498200 ms.
    - `v252_default` `emit_trace_cc_runs`: 1.081648 / 0.930958 / 1.100123 ms; median 1.081648 ms.
    - `v253_row_evidence` `emit_trace_cc_runs`: 0.957709 / 1.001303 / 0.928394 ms; median 0.957709 ms.
- Findings:
  - The emit-side evidence is semantically safe and shows a real median p95 emit reduction of about 124 us.
  - The separate sidecar pass adds about 250 us to `mask_cell_stats`, so total p95 regresses by about 251 us.
- Decision:
  - Reject V253 as a separate-pass implementation.
  - Keep the idea alive only as V254: evidence must be produced while the NEON cell stats loop already has the row vectors in registers/cache.
  - Source cleanup: V253 source path was removed after V254/V255 also failed.

## V241 candidate - active-cell prune sweep on V235

- Status: rejected env sweep.
- Code shape:
  - Start from promoted `V235` defaults.
  - No source behavior change before the sweep.
  - Test whether stricter active-cell pruning can reduce `emit_trace_cc_runs` by preventing weak mixed/full cells from entering emit at all.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v235_default:' --case 'v241_iso_count3:EIDOS_ISOLATED_MIXED_CELL_SUPPORT_COUNT=3' --case 'v241_iso_min16:EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE=16' --case 'v241_iso_rad1:EIDOS_ISOLATED_MIXED_CELL_RADIUS=1' --case 'v241_mix11:FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE=11' --case 'v241_mix12:FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE=12' --case 'v241_full_count2:EIDOS_LOW_CONTRAST_FULL_CELL_SUPPORT_COUNT=2' --case 'v241_full_min14:EIDOS_LOW_CONTRAST_FULL_CELL_MIN_RANGE=14' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v241-active-cell-prune-sweep --allow-fail`
- Result:
  - Sweep artifact:
    - `metrics/cm5-fastedge-runs-v241-active-cell-prune-sweep/20260708T133015Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - Verification artifact:
    - `metrics/cm5-fastedge-runs-v241-active-cell-prune-verify/20260708T133058Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - One-repeat sweep:
    - `v235_default`: 1366 detections, detect p95 1.775454 ms, `emit_trace_cc_runs` p95 1.035576 ms.
    - `v241_full_count2`: 1366 detections, detect p95 1.759989 ms, `emit_trace_cc_runs` p95 0.901733 ms.
    - `v241_iso_count3`: 1366 detections, detect p95 1.773604 ms, `emit_trace_cc_runs` p95 0.989478 ms.
    - `v241_mix11`: 1364 detections, rejected for lost detections.
    - `v241_mix12`: 1363 detections, rejected for lost detections.
  - Five-repeat verification:
    - `v235_default` detect p95 values: 1.752410 / 1.763969 / 1.722255 / 1.781366 / 1.823808, median 1.763969.
    - `v241_full_count2` detect p95 values: 2.166450 / 2.358375 / 2.150989 / 1.768309 / 1.803679, median 2.150989.
    - `v241_iso_count3` detect p95 values: 2.068039 / 1.869746 / 1.813420 / 2.313351 / 1.873511, median 1.873511.
  - Work counters showed `v241_full_count2` did not materially reduce work:
    - default `cc_run_count` avg/p95 5285.8 / 9615.1.
    - full_count2 `cc_run_count` avg/p95 5287.1 / 9617.4.
- Decision:
  - Reject. The apparent one-repeat win did not survive verification and did not correlate with reduced CC work.
  - No source/default change.

## V242 candidate - active-cell filter ablation on V235

- Status: rejected env sweep.
- Code shape:
  - Start from promoted `V235` defaults.
  - No source behavior change before the sweep.
  - Measure whether the current mixed/full support filters are worth their branchy neighbor checks by disabling them individually and together.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v235_default:' --case 'v242_no_low_full:EIDOS_LOW_CONTRAST_FULL_CELL_MIN_RANGE=0' --case 'v242_no_iso_mixed:EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE=0' --case 'v242_no_filters:EIDOS_LOW_CONTRAST_FULL_CELL_MIN_RANGE=0,EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE=0' --case 'v242_no_low_full_iso_rad1:EIDOS_LOW_CONTRAST_FULL_CELL_MIN_RANGE=0,EIDOS_ISOLATED_MIXED_CELL_RADIUS=1' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v242-filter-ablation --allow-fail`
- Result:
  - Sweep artifact:
    - `metrics/cm5-fastedge-runs-v242-filter-ablation/20260708T133215Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - Focused verification artifact:
    - `metrics/cm5-fastedge-runs-v242-no-iso-mixed-verify/20260708T133242Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - One-repeat sweep:
    - `v235_default`: 1366 detections, detect p95 2.113337 ms, `emit_trace_cc_runs` p95 1.139912 ms.
    - `v242_no_low_full`: 1366 detections, detect p95 2.057461 ms, `emit_trace_cc_runs` p95 1.079003 ms.
    - `v242_no_iso_mixed`: 1366 detections, detect p95 1.742634 ms, `emit_trace_cc_runs` p95 0.906821 ms.
    - `v242_no_filters`: 1366 detections, detect p95 1.899920 ms, `emit_trace_cc_runs` p95 0.992663 ms.
  - Seven-repeat no-iso-mixed verification:
    - `v235_default` detect p95 values: 1.780237 / 1.744708 / 1.768876 / 1.836745 / 1.835697 / 1.755610 / 1.814783, median 1.780237.
    - `v242_no_iso_mixed` detect p95 values: 1.827237 / 1.956498 / 1.808452 / 2.044563 / 1.789698 / 1.748999 / 1.965460, median 1.827237.
    - `v235_default` `emit_trace_cc_runs` p95 median 0.958847 ms.
    - `v242_no_iso_mixed` `emit_trace_cc_runs` p95 median 1.053873 ms.
- Decision:
  - Reject. Removing the isolated mixed-cell filter looked good in one noisy sweep but worsened repeat median wall and emit p95.
  - No source/default change.

## V243 rejected - skip run pixel count sanity

- Status: rejected env sanity sweep.
- Code shape:
  - Start from promoted `V235` defaults.
  - Test existing pixel-count skip envs without source changes.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v243-skip-counts-sanity/20260708T133439Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
- Command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v235_default:' --case 'v243_skip_run_counts:FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1' --case 'v243_skip_trace_counts:FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1' --case 'v243_skip_both_counts:FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1,FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v243-skip-counts-sanity --allow-fail`
- Result:
  - All cases preserved 1366 detections.
  - `v235_default` detect p95 1.835429 ms.
  - `v243_skip_run_counts` detect p95 2.792078 ms.
  - `v243_skip_trace_counts` detect p95 1.888518 ms.
  - `v243_skip_both_counts` detect p95 1.830454 ms.
- Decision:
  - Reject. The only non-losing case was a tiny one-repeat tie and does not justify changing defaults.
  - No source/default change.

## V244 candidate - grouped16 push specialization

- Status: rejected code probe; code removed.
- Code shape:
  - Start from promoted `V235` defaults.
  - Add opt-in `FASTEDGE_DIRECT_GROUPED16_PUSH=1`.
  - In grouped same-cutoff 16-wide spans, push each 16-bit chunk through the existing specialized `push_bitmask16_component_run_entries` helper when run-gap filling is off; fall back to the generic 64-bit helper otherwise.
- CM5 command shape:
  - Probe: `scripts/cm5-fastedge-run.sh --preset none --case 'v244_default_off:' --case 'v244_grouped16:FASTEDGE_DIRECT_GROUPED16_PUSH=1' --repeats 1 --threads 2 --baseline-csv none --out metrics/cm5-fastedge-runs-v244-grouped16-push --allow-fail`
  - Verify: `scripts/cm5-fastedge-run.sh --preset none --case 'v244_default_off:' --case 'v244_grouped16:FASTEDGE_DIRECT_GROUPED16_PUSH=1' --repeats 5 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v244-grouped16-push-verify --allow-fail`
- Result:
  - Probe artifact:
    - `metrics/cm5-fastedge-runs-v244-grouped16-push/20260708T133655Z_e6f8e2257853_7b7d21202d86_2b35b92bf7d6/`
  - Verify artifact:
    - `metrics/cm5-fastedge-runs-v244-grouped16-push-verify/20260708T133720Z_e6f8e2257853_7b7d21202d86_2b35b92bf7d6/`
  - Probe preserved 1366 detections and looked slightly positive:
    - `v244_default_off` detect p95 1.918847 ms, `emit_trace_cc_runs` p95 1.065062 ms.
    - `v244_grouped16` detect p95 1.872210 ms, `emit_trace_cc_runs` p95 1.018898 ms.
  - Five-repeat verification contradicted the probe:
    - `v244_default_off` detect p95 values: 1.901956 / 1.752928 / 1.761419 / 1.740149 / 1.787387, median 1.761419.
    - `v244_grouped16` detect p95 values: 1.942310 / 2.017865 / 1.815043 / 1.814218 / 1.792185, median 1.815043.
    - `v244_default_off` `emit_trace_cc_runs` p95 median 0.912319 ms.
    - `v244_grouped16` `emit_trace_cc_runs` p95 median 0.998145 ms.
- Decision:
  - Reject. Chunking grouped 16-wide pushes through the 16-bit helper worsened repeat emit/publish and wall p95.
  - Remove `FASTEDGE_DIRECT_GROUPED16_PUSH` and helper code.

## V245 candidate - current row drain/capacity sanity

- Status: rejected env sweep.
- Code shape:
  - Start from promoted `V235` defaults after V244 code removal.
  - Recheck row-slab bulk drain and row capacity divisor choices under the current binary/defaults.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v235_default:' --case 'v245_no_bulk_drain:FASTEDGE_DIRECT_SLAB_BULK_DRAIN_ROWS=0' --case 'v245_cap4:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=4' --case 'v245_cap16:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=16' --case 'v245_cap32:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v245-row-drain-cap-sanity --allow-fail`
- Result:
  - CM5 artifact:
    - `metrics/cm5-fastedge-runs-v245-row-drain-cap-sanity/20260708T133948Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - All cases preserved 1366 detections.
  - `v235_default`: detect p95 1.744493 ms, internal p95 1.730205 ms.
  - `v245_no_bulk_drain`: detect p95 1.859786 ms, internal p95 1.843172 ms.
  - `v245_cap4`: detect p95 2.053503 ms, internal p95 2.010337 ms.
  - `v245_cap16`: detect p95 1.762631 ms, internal p95 1.747325 ms.
  - `v245_cap32`: detect p95 1.916550 ms, internal p95 1.904496 ms.
- Decision:
  - Reject. Current bulk drain on and row cap divisor 8 remain better than this sweep.
  - No source/default change.

## V246 promoted - disable lean pair pending by default

- Status: promoted baseline.
- Code shape:
  - Start from promoted `V235` defaults.
  - Recheck current grouping knobs under the current binary/defaults.
  - Promote `FASTEDGE_DIRECT_LEAN_PAIR_PENDING=0` in `tools/fastedge-env/src/lib.rs`.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v235_default:' --case 'v246_no_same_cutoff:FASTEDGE_DIRECT_ROW_GROUP_SAME_CUTOFF=0' --case 'v246_auto4:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4' --case 'v246_auto0:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=0' --case 'v246_no_pair:FASTEDGE_DIRECT_LEAN_PAIR_PENDING=0' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v246-grouping-sanity --allow-fail`
- Result:
  - Sweep artifact:
    - `metrics/cm5-fastedge-runs-v246-grouping-sanity/20260708T134026Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - Verification artifact:
    - `metrics/cm5-fastedge-runs-v246-grouping-verify/20260708T134052Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - Baked proof artifact:
    - `metrics/cm5-fastedge-runs-v246-baked-pair-off-proof/20260708T134253Z_e6f8e2257853_3e12ac581f5d_45cff2357dfb/`
  - One-repeat sweep:
    - `v235_default`: 1366 detections, detect p95 1.944437 ms, `emit_trace_cc_runs` p95 1.058961 ms.
    - `v246_auto0`: 1366 detections, detect p95 1.814949 ms, `emit_trace_cc_runs` p95 0.919713 ms.
    - `v246_no_pair`: 1366 detections, detect p95 1.795238 ms, `emit_trace_cc_runs` p95 0.971597 ms.
  - Five-repeat verification:
    - `v235_default` detect p95 values: 1.894393 / 1.959887 / 2.156923 / 1.964876 / 1.781150, median 1.959887.
    - `v246_auto0` detect p95 values: 1.855856 / 1.797487 / 2.003166 / 1.813882 / 1.808649, median 1.813882.
    - `v246_no_pair` detect p95 values: 1.740901 / 1.783196 / 1.764647 / 2.038271 / 1.734402, median 1.764647.
    - `v246_auto0_no_pair` detect p95 values: 2.209788 / 1.789685 / 1.812951 / 2.189322 / 2.159686, median 2.159686.
    - `v235_default` `emit_trace_cc_runs` p95 median 1.018663 ms.
    - `v246_no_pair` `emit_trace_cc_runs` p95 median 0.971692 ms.
  - Baked proof:
    - `v246_default_baked` detections: 1366 in all five repeats.
    - `v235_explicit_pair_on` detections: 1366 in all five repeats.
    - `v246_default_baked` detect p95 values: 1.933753 / 1.791099 / 1.793868 / 1.791790 / 1.827064, median 1.793868.
    - `v235_explicit_pair_on` detect p95 values: 2.129084 / 1.746340 / 1.842249 / 1.850800 / 1.900473, median 1.850800.
    - `v246_default_baked` internal p95 median 1.779073 ms.
    - `v235_explicit_pair_on` internal p95 median 1.828847 ms.
    - `v246_default_baked` `emit_trace_cc_runs` p95 median 1.002259 ms.
    - `v235_explicit_pair_on` `emit_trace_cc_runs` p95 median 1.043090 ms.
- Decision:
  - Promote `FASTEDGE_DIRECT_LEAN_PAIR_PENDING=0` as the V246 default.
  - Do not bake `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=0`; it was positive but weaker than no-pair and the combo regressed.
  - This is a real but modest win: repeat-verified baked median wall p95 improved by about 57 us versus explicit old pair-on, and emit p95 median improved by about 41 us.

## V247 diagnostic - V246 emit/publish counter refresh

- Status: diagnostic complete.
- Code shape:
  - Start from promoted `V246` defaults.
  - No source/default change.
  - Enable existing row-stage/emit-detail profiling counters to refresh the current hot work shape after lean pair pending was disabled.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v247_v246_emit_profile:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v247-v246-emit-profile --allow-fail`
- Result:
  - CM5 artifact:
    - `metrics/cm5-fastedge-runs-v247-v246-emit-profile/20260708T134600Z_e6f8e2257853_3e12ac581f5d_45cff2357dfb/`
  - Preserved 1366 detections.
  - Profiled timing is not a speed comparison; profiling inflated `detect_wall` p95 to 2.072023 ms.
  - Current V246 p95 work shape:
    - `emit_trace_cc_runs` p95 1.133460 ms.
    - `trace_publish` p95 0.841742 ms.
    - `trace_publish_row_emit` p95 0.438315 ms.
    - `trace_slab_cell_fill` p95 0.398773 ms.
    - `trace_publish_unaccounted` p95 0.363316 ms.
    - `trace_relabel` p95 0.175078 ms.
  - Current V246 p95 counters:
    - `cc_run_count` 9615.150.
    - `trace_emit_slab_vec_row_runs` 9292.200.
    - `trace_emit_single_bitmask16_rows` 15088.800.
    - `trace_emit_single16_zero_masks` 5483.750.
    - `trace_emit_single16_full_masks` 2757.900.
    - `trace_emit_single16_mixed_masks` 8394.150.
    - `trace_emit_grouped_mask_rows` 7488.800.
    - `trace_emit_grouped_zero_masks` 1834.100.
    - `trace_emit_grouped_full_masks` 1437.050.
    - `trace_emit_grouped_mixed_masks` 4195.650.
    - `trace_emit_dispatch_pair_same` 468.050.
    - `trace_emit_dispatch_single_partial` 943.050.
- Decision:
  - Diagnostic only; no behavior change.
  - The hot shape remains row-vector slab emit/publish. Pair-off reduced timing but did not eliminate same-cutoff grouped rows.

## V248 candidate - V246 same-cutoff grouping retest

- Status: rejected env sweep.
- Code shape:
  - Start from promoted `V246` defaults.
  - No source change before the sweep.
  - Retest same-cutoff grouping under baked pair-off, since the earlier `no_same_cutoff` sanity was run before `FASTEDGE_DIRECT_LEAN_PAIR_PENDING=0` became default.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v246_default:' --case 'v248_no_same_cutoff:FASTEDGE_DIRECT_ROW_GROUP_SAME_CUTOFF=0' --case 'v248_no_same_cutoff_auto0:FASTEDGE_DIRECT_ROW_GROUP_SAME_CUTOFF=0,EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=0' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v248-v246-same-cutoff-retune --allow-fail`
- Result:
  - CM5 artifact:
    - `metrics/cm5-fastedge-runs-v248-v246-same-cutoff-retune/20260708T134707Z_e6f8e2257853_3e12ac581f5d_45cff2357dfb/`
  - All cases preserved 1366 detections.
  - `v246_default`: detect p95 1.824872 ms, `emit_trace_cc_runs` p95 0.973307 ms, `trace_publish` p95 0.655466 ms.
  - `v248_no_same_cutoff`: detect p95 1.837772 ms, `emit_trace_cc_runs` p95 0.981583 ms, `trace_publish` p95 0.650497 ms.
  - `v248_no_same_cutoff_auto0`: detect p95 2.185250 ms, `emit_trace_cc_runs` p95 1.171394 ms, `trace_publish` p95 0.850809 ms.
- Decision:
  - Reject. Same-cutoff grouping still should stay on under V246 pair-off; disabling it did not improve wall/internal/emit p95.

## V249 diagnostic - V246 label-op counter refresh

- Status: diagnostic complete.
- Code shape:
  - Start from promoted `V246` defaults.
  - No source/default change.
  - Enable existing label-op counters to see whether `trace_publish_unaccounted` is label/find/scan related or elsewhere.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v249_v246_label_ops:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v249-v246-label-ops --allow-fail`
- Result:
  - CM5 artifact:
    - `metrics/cm5-fastedge-runs-v249-v246-label-ops/20260708T134744Z_e6f8e2257853_3e12ac581f5d_45cff2357dfb/`
  - Preserved 1366 detections.
  - Profiled timing is not a speed comparison; `detect_wall` p95 was 1.988061 ms.
  - Label/publish counters:
    - `trace_publish` p95 0.792182 ms.
    - `trace_publish_row_emit` p95 0.453089 ms.
    - `trace_publish_row_label` p95 0.096968 ms.
    - `trace_publish_unaccounted` p95 0.302527 ms.
    - `trace_relabel` p95 0.174742 ms.
    - `trace_label_new_count` p95 701.850.
    - `trace_label_union_count` p95 370.050.
    - `trace_label_find_count` p95 370.050.
    - `trace_label_previous_scan_count` p95 9217.950.
    - `trace_label_overlap_count` p95 9217.950.
- Decision:
  - Diagnostic only; no behavior change.
  - Labeling is real work, but row emit/cell fill and row-run volume remain the bigger target.

## V250 candidate - V246 publish/relabel structure retest

- Status: rejected env sweep.
- Code shape:
  - Start from promoted `V246` defaults.
  - No source change before the sweep.
  - Retest existing publish/relabel structural toggles under the current baseline.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v246_default:' --case 'v250_no_label_range:FASTEDGE_DIRECT_LABEL_RANGE_APPLY=0' --case 'v250_no_par_relabel:FASTEDGE_DIRECT_PAR_RELABEL_FAST_BOUNDS=0' --case 'v250_no_reuse_bounds:TRACE_REUSE_BOUNDS_TOUCHED_ROOTS=0' --case 'v250_no_lazy_candidate:TRACE_COMPACT_LAZY_CANDIDATE_RESET=0' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v250-v246-publish-relabel --allow-fail`
- Result:
  - CM5 artifact:
    - `metrics/cm5-fastedge-runs-v250-v246-publish-relabel/20260708T134849Z_e6f8e2257853_3e12ac581f5d_45cff2357dfb/`
  - All cases preserved 1366 detections.
  - `v246_default`: detect p95 1.780484 ms, `emit_trace_cc_runs` p95 0.930775 ms, `trace_publish` p95 0.621716 ms.
  - `v250_no_label_range`: detect p95 1.804179 ms, `emit_trace_cc_runs` p95 0.966713 ms, `trace_publish` p95 0.667682 ms.
  - `v250_no_par_relabel`: detect p95 1.899252 ms, `emit_trace_cc_runs` p95 1.008279 ms, `trace_publish` p95 0.621783 ms.
  - `v250_no_reuse_bounds`: detect p95 1.824533 ms, `emit_trace_cc_runs` p95 1.049872 ms, `trace_publish` p95 0.629768 ms.
  - `v250_no_lazy_candidate`: detect p95 1.992759 ms, `emit_trace_cc_runs` p95 1.072355 ms, `trace_publish` p95 0.760411 ms.
- Decision:
  - Reject. Existing publish/relabel toggles do not beat the V246 default.

## V251 candidate - V246 V207 zero-precheck retest

- Status: rejected env sweep.
- Code shape:
  - Start from promoted `V246` defaults.
  - No source change before the sweep.
  - Retest the old scalar single16 zero precheck under V246 pair-off, because V247 still shows many exact single16 zero masks even though V235 rejected default-on.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v246_default:' --case 'v251_v207_precheck_on:FASTEDGE_V207_SPAN16_ZERO_PRECHECK=1' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v251-v246-v207-precheck --allow-fail`
- Result:
  - CM5 artifact:
    - `metrics/cm5-fastedge-runs-v251-v246-v207-precheck/20260708T134934Z_e6f8e2257853_3e12ac581f5d_45cff2357dfb/`
  - Both cases preserved 1366 detections.
  - `v246_default`: detect p95 1.789347 ms, `emit_trace_cc_runs` p95 0.919798 ms, `trace_publish` p95 0.586187 ms.
  - `v251_v207_precheck_on`: detect p95 1.919885 ms, `emit_trace_cc_runs` p95 1.032921 ms, `trace_publish` p95 0.767670 ms.
- Decision:
  - Reject. The old scalar zero precheck remains slower under V246.
  - This reinforces V237/V247: zero rows are common, but row evidence must be produced upstream/sidecar-style rather than by adding scalar checks in emit.

## V252 promoted - V246 hybrid32 bitset routing

- Status: promoted baseline.
- Code shape:
  - Start from promoted `V246` defaults.
  - Retest existing slab bitset hybrid cutoff routing now that lean pair pending is off by default.
  - Promote `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32` in `tools/fastedge-env/src/lib.rs`.
- CM5 command shape:
  - `scripts/cm5-fastedge-run.sh --preset none --case 'v246_default64:' --case 'v252_hybrid32:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32' --case 'v252_hybrid96:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=96' --case 'v252_all_bitset:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=9999' --repeats 1 --threads 2 --baseline-csv none --no-build --no-upload --out metrics/cm5-fastedge-runs-v252-v246-bitset-routing --allow-fail`
- Result:
  - Sweep artifact:
    - `metrics/cm5-fastedge-runs-v252-v246-bitset-routing/20260708T135107Z_e6f8e2257853_3e12ac581f5d_45cff2357dfb/`
  - Focused verification artifact:
    - `metrics/cm5-fastedge-runs-v252-v246-hybrid32-verify/20260708T135134Z_e6f8e2257853_3e12ac581f5d_45cff2357dfb/`
  - Baked proof artifact:
    - `metrics/cm5-fastedge-runs-v252-baked-hybrid32-proof/20260708T135320Z_e6f8e2257853_4d6bd5d7a96b_798e1c067ec9/`
  - One-repeat sweep:
    - `v246_default64`: 1366 detections, detect p95 1.802548 ms, `emit_trace_cc_runs` p95 0.979067 ms, `trace_publish` p95 0.644559 ms.
    - `v252_hybrid32`: 1366 detections, detect p95 1.786235 ms, `emit_trace_cc_runs` p95 0.917882 ms, `trace_publish` p95 0.626842 ms.
    - `v252_hybrid96`: 1366 detections, detect p95 2.076955 ms, rejected.
    - `v252_all_bitset`: 1366 detections, detect p95 1.815201 ms, rejected.
  - Five-repeat hybrid32 verification:
    - `v246_default64` detect p95 values: 2.166724 / 1.854636 / 2.076623 / 1.745688 / 1.797017, median 1.854636.
    - `v252_hybrid32` detect p95 values: 1.837082 / 1.835108 / 1.934959 / 1.841763 / 1.987817, median 1.841763.
    - `v246_default64` `emit_trace_cc_runs` p95 median 1.063004 ms.
    - `v252_hybrid32` `emit_trace_cc_runs` p95 median 0.967493 ms.
    - `v246_default64` `trace_publish` p95 median 0.735482 ms.
    - `v252_hybrid32` `trace_publish` p95 median 0.641817 ms.
  - Baked proof:
    - `v252_default_baked` detections: 1366 in all five repeats.
    - `v246_explicit64` detections: 1366 in all five repeats.
    - `v252_default_baked` detect p95 values: 1.827467 / 1.767242 / 1.808099 / 1.831023 / 1.927392, median 1.827467.
    - `v246_explicit64` detect p95 values: 2.123178 / 1.847154 / 2.082824 / 1.809562 / 1.754849, median 1.847154.
    - `v252_default_baked` internal p95 median 1.810014 ms.
    - `v246_explicit64` internal p95 median 1.832959 ms.
    - `v252_default_baked` `emit_trace_cc_runs` p95 median 0.953796 ms.
    - `v246_explicit64` `emit_trace_cc_runs` p95 median 1.061270 ms.
    - `v252_default_baked` `trace_publish` p95 median 0.617375 ms.
    - `v246_explicit64` `trace_publish` p95 median 0.648215 ms.
- Decision:
  - Promote `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32` as the V252 default.
  - This is a modest wall win but a clear emit/publish win: baked median wall p95 improved by about 20 us, emit p95 by about 107 us, and publish p95 by about 31 us versus explicit64.

Version rules:

- A `V#` is a promoted baseline or meaningful candidate with a concrete code/data path.
- Any non-trivial code path probe must be named before testing as `V#-<short-name>` in the artifact path.
- Do not run CM5 detector timing under anonymous names like `current`, `probe`, `test`, or `default` unless that label is inside a versioned artifact directory and compared to an explicit version.
- Failed probes stay under the version that tested them; they do not get promoted.
- A rejected probe does not become the working baseline and its code must be reverted unless explicitly called out as kept instrumentation.
- Every version needs a CM5 artifact or an explicit note that it is historical-only.
- Worktrees, when used, live under `/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/worktrees/`.

Required result block for every new `V#`:

- Status: promoted, candidate, diagnostic, or rejected.
- Code shape: exact path/env/behavior change.
- CM5 artifact: versioned output directory.
- Command shape: enough to rerun the exact case.
- Result: detections, `detect_wall` p95, and the stage p95s relevant to the hypothesis.
- Decision: why it is promoted or rejected, and whether any code/instrumentation stayed.

Current version map:

- `V0`: old 1366-detection regular baseline report.
- `V0-clean`: clean rerunnable worktree at commit `e6f8e2257`.
- `V1`: V1 detector harness baseline.
- `V2`: V1 harness with fastedge profile mask args.
- `V3`: regular detector merge-gap-1 candidate.
- `V4`: instrumentation split for row-stage profiling.
- `V5`: slab emit env-key cleanup; grouping speed probes rejected.
- `V6`: current kept code baseline, slab gray row precheck.
- `V7`: previous promoted baseline, prechecked slab row reads plus full-mask run fast path.
- `V8`: rejected probe family; split balance, cache, gap fill, support filter, active scope, and same-cutoff reader did not promote.
- `V9`: rejected decode helper/source-snap probe family.
- `V10`: rejected label diagnostic aggregation-off code probe.
- `V11`: rejected mask-side env gate caching code probe.
- `V12`: rejected row publish structural matrix.
- `V13`: rejected combined row publish/source-snap-off matrix.
- `V14`: rejected serial two-range publish code probe; diagnostic finding kept.
- `V15`: rejected two-range publish scheduling code probe.
- `V16`: rejected failed-local split family pruning env probe.
- `V17`: rejected failed-local pregate mode env probe.
- `V18`: rejected no-point pregate cap env probe.
- `V19`: rejected delta-before-point failed-local pregate code probe.
- `V20`: rejected two-range online geometry sidecar env probe.
- `V21`: rejected four/eight band CC publish env probe.
- `V22`: rejected grouped exact failed-local pregate code probe.
- `V23`: rejected full-range lean publish code probe; promising in one verify, contradicted by default sanity.
- `V24`: rejected active-cell side-output skip code probe.
- `V25`: rejected bulk row-offset join code probe.
- `V26`: rejected bottom-workspace clear env probe.
- `V27`: rejected current-baseline combo env matrix.
- `V28`: rejected failed-local edge-refine env matrix.
- `V29`: completed hot-frame row-stage CC/publish diagnostic.
- `V30`: previous promoted baseline, slab row reserve divisor 8.
- `V31`: rejected fine tune of slab row reserve divisor around V30.
- `V32`: rejected single-pass no-filter slab row append.
- `V33`: completed diagnostic, V30 row-stage CC/publish profile.
- `V34`: previous promoted baseline, bulk drain slab rows after V30 reserve pass.
- `V35`: rejected coalesce consecutive full-cell slab spans.
- `V36`: rejected carry no-filter slab row ranges into label loop.
- `V37`: completed diagnostic, V34 row-stage CC/publish profile.
- `V38`: completed diagnostic, split two-range publish timing into top/bottom child buckets.
- `V39`: rejected env probe, adaptive two-range split not stable enough for default.
- `V40`: rejected env diagnostic, existing serial four-band split path.
- `V41`: rejected env diagnostic, disabling two-range parallel path loses detections.
- `V42`: previous promoted baseline, slab bitset row emitter default.
- `V43`: rejected env probe, slab bitset tuning matrix.
- `V44`: rejected code probe, cache slab bitset env gates.
- `V45`: current promoted baseline, failed-local split-after-transform default.
- `V46`: rejected code probe, env-gated serial two-range publish.
- `V47`: rejected env diagnostic, mask prep/cell16 preset gates.
- `V48`: completed diagnostic, V45 row-stage attribution refresh.
- `V49`: diagnostic env probe, skip reported mask pixel count gates, not promoted.
- `V50`: rejected code probe, trusted slab-bitset row slices inside row emit.
- `V51`: rejected code probe, env-gated trusted row-label offsets after slab bitset emit.
- `V52`: rejected code probe, env-gated slab bitset fast drain branch hoist.
- `V53`: rejected code probe, env-gated two-range row-offset append resize.
- `V54`: rejected env diagnostic, current-baseline fixed split balance retest.
- `V55`: rejected env diagnostic, current-baseline active-cell auto-group retest.
- `V56`: rejected code probe, slab bitset clean-write path without dirty/nonzero bookkeeping branches.
- `V57`: rejected code probe, env-gated slab bitset band word-window drain.
- `V58`: rejected code probe, env-gated slab bitset endpoint word-window drain.
- `V59`: completed diagnostic, V45 row-stage/detail attribution refresh after V57/V58 rejects.
- `V60`: rejected env diagnostic, current-baseline partial-cell hot gate retest.
- `V61`: rejected env/code probe family after V60; not a baseline.
- `V62`: completed diagnostic, current-baseline row-stage/publish attribution refresh.
- `V63`: rejected code probe, trace publish/unaccounted attempt.
- `V64`: completed diagnostic, row-stage timing refresh after V63 revert.
- `V65`: rejected code probe; reverted before continuing.
- `V66`: rejected diagnostic, one-thread V45 timing.
- `V67`: completed diagnostic, mask-prep grid split instrumentation kept.
- `V68`: rejected code probe, exact-rectangle cell16 stats fast path reverted.
- `V69`: completed diagnostic, slab bitset emitter timing split instrumentation kept.
- `V70`: completed diagnostic, non-bitset slab-row emitter timing split instrumentation kept.
- `V71`: rejected env probe, slab bitset hybrid cutoff refresh.
- `V72`: rejected env probe, row-major fallback versus slab-row fill.
- `V73`: rejected env probe, lean gap merge controls.
- `V74`: rejected code probe, no-gap-fill bitmask run expansion fast path reverted.
- `V75`: completed diagnostic, non-bitset slab cell-fill substage timer fields kept behind explicit V76 gate.
- `V76`: completed diagnostic, low-overhead slab fill counters; V75 nested timers gated.
- `V77`: rejected code probe, frame-buffer bitmask16 reader reverted.
- `V78`: rejected code probe, inline full-16 push contradicted by baked default verification and reverted.
- `V79`: rejected code probe, specialized span-16 bitmask run push reverted.
- `V80`: rejected env probe, current-baseline slab bitset hybrid cutoff refresh.
- `V81`: rejected code probe, active-cell side-output suppression reverted.
- `V82`: rejected env probe, disabling current-component boundary-extrema quads loses detections.
- `V83`: rejected code probe, source-quad snap config cache reverted.
- `V84`: diagnostic, isolated CM5 mask/CC micro-suite for row-stage emit shape.
- `V85`: rejected env probe, global mixed-cell min-range sweep loses detections.
- `V86`: previous promoted baseline, selective isolated-mixed-cell filter defaults.
- `V87`: rejected env probe, fine sweep around V86 selective mixed-cell filter.
- `V88`: diagnostic, V86 emit row/detail split.
- `V89`: rejected/candidate env probe, split balance not stable enough alone.
- `V90`: rejected env probe, row-emission backend sweep.
- `V91`: rejected env probe, publish-structure retest.
- `V92`: rejected code probe, true serial two-range publish reverted.
- `V93`: rejected code probe, adaptive serial publish by active-cell pre-count reverted after bake check.
- `V94`: rejected env/code combo, split55 plus adaptive serial active<=2000 did not beat V86 after bake check.
- `V95`: diagnostic, one-thread publish-tail sanity.
- `V96`: rejected env probe, streaming row-run vertical support filter.
- `V97`: rejected env probe, lean active-cell grouping retest.
- `V98`: promoted baseline, cached stable row-stage env gates.
- `V99`: rejected env probe, post-publish relabel/bounds structure sweep.
- `V100`: diagnostic, V98 row-stage/detail profiling refresh.
- `V101`: rejected env probe, unrolled same-cutoff NEON grouped bit reads.
- `V102`: rejected code probe, baked prechecked same-cutoff NEON unroll reverted.
- `V103`: rejected code probe, direct 16-bit slab OR reverted.
- `V104`: rejected env probe, failed-local split attempt cap sweep.
- `V105`: rejected env probe, failed-local split kind ablation.
- `V106`: rejected env probe, failed-local pregate point-exact toggle.
- `V107`: previous promoted baseline, cache failed-local split-kind env flags.
- `V108`: promoted baseline, cache failed-local decode/pregate env settings.
- `V109`: rejected code probe, row publish/profile env cache reverted.
- `V110`: promoted baseline, source quad snap default off.
- `V111`: rejected env probe, V110 split-balance refresh.
- `V112`: completed diagnostic, V110 row-stage profile refresh.
- `V113`: promoted baseline, slab emit rows default off.
- `V114`: completed diagnostic, V113 row-stage profile refresh.
- `V115`: rejected env probe, V113 hybrid/bitset combo sweep.
- `V116`: promoted baseline, cache row-emitter dispatch env gates.
- `V117`: rejected env probe, slab row reserve divisor sweep.
- `V118`: promoted baseline, active-cell auto-group default 8.
- `V119`: rejected code probe, finishing active-cell grouping config cache did not improve p95.
- `V120`: rejected code probe, slab fallback row-local borrows regressed row stage.
- `V121`: completed diagnostic, V118 row-stage profile refresh.
- `V122`: completed diagnostic, slab fill detail profile.
- `V123`: promoted baseline, specialized 16-bit run-entry push.
- `V150`: diagnostic, source-split emit mask counters for grouped versus single16 row reads.
- `V151`: rejected code probe, opt-in NEON hetero-16 active-cell grouping reverted after baked check.
- `V152`: rejected env probe, row-tail control interaction sweep did not beat default.
- `V153`: rejected code probe, weak mixed-cell exact dark-count selector gate did not remove work.
- `V154`: rejected code probe, bitset slab emitter row-range precheck regressed row-stage p95.
- `V155`: diagnostic, current reverted baseline row-stage/detail profile after V153/V154 rejects.
- `V156`: diagnostic, intrusive slab-fill detail timers for current reverted baseline.
- `V157`: rejected code probe, band-loop row-stage env cache regressed wall tail and was reverted.
- `V158`: rejected code probe, row-major slab-bitset fill preserved outputs but regressed row-stage p95.
- `V159`: rejected code probe, clean-default slab-bitset branch split preserved outputs but did not improve paired 3-run wall p95.
- `V160`: rejected code probe, merge-gap-1 slab-bitset row scanner retest preserved outputs but worsened paired p95.
- `V161`: diagnostic, mixed-cell feature capture for row-stage pruning design.
- `V162`: rejected code probe, mixed-cutoff adjacent 16-wide slab-bitset grouping reverted.
- `V163`: diagnostic, current-baseline active-scope cell retest showed identical work shape.
- `V164`: diagnostic, existing direct trace ROI union-gate retest.
- `V165`: rejected code probe, ROI-derived active-cell scope through `cell_keep` reverted.
- `V171`: rejected code probe, slab bitset direct OR16 helper reverted after baked proof regressed emit/wall p95.
- `V172`: diagnostic, row-emitter backend attribution counters show p95 row-run tail is row-vector slab, not bitset slab.
- `V173`: diagnostic, intrusive row-vector slab detail timers show row emit dominated by loop/control/unaccounted rather than a single helper.
- `V174`: rejected env probe, mid hybrid cutoffs 40/48/56 preserved detections but did not beat default64 p95.
- `V175`: rejected code probe, packed pending row-vector slab state preserved detections but baked proof regressed wall/internal p95; code reverted.
- `V176`: rejected code probe, edge-mask 16-bit run expansion preserved detections but baked proof regressed wall/internal p95; code reverted.
- `V177`: rejected code probe, persistent root-run relabel scratch preserved detections but badly regressed wall/internal p95; code reverted.
- `V178`: rejected env probe, all-bitset slab routing preserved detections and improved emit/publish means but worsened wall p95 median/downstream timing.
- `V179`: kept opt-in diagnostic, `FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1` exports row-label new/union/find/scan/overlap counters.
- `V180`: rejected env probe, `FASTEDGE_DIRECT_FILL_RUN_GAPS=1` preserved detections but left run/label counters unchanged and worsened countered wall p95.
- `V181`: rejected code probe, ordered-overlap row-label fast path preserved detections and improved opt-in A/B, but baked/no-upload verification did not reproduce; code reverted.
- `V182`: rejected env/default probe, cap32 preserved detections in env A/B but the no-env baked proof was invalidated by live env defaults still forcing cap8; fallback code reverted.
- `V183`: rejected env probe, active-cell group/cap32 combined retest preserved detections but did not reliably beat the real live default.
- `V184`: rejected code probe, full-cell batching preserved detections but did not improve wall p95; code reverted.
- `V185`: rejected code probe, row-major direct vector-slab emitter preserved detections but regressed emit/publish and wall p95; code reverted.
- `V186`: rejected code probe, eight-cell NEON cell16 stats preserved detections but regressed mask cell stats and wall p95; code reverted.
- `V187`: rejected code probe, tile32/cell16 grid specialization preserved detections and shaved grid microseconds but regressed wall/mask p95; code reverted.
- `V188`: rejected code probe, fused slab drain plus immediate row labeling preserved detections but baked/no-build verification did not beat explicit off; code reverted.
- `V189`: diagnostic, current row-stage emit and label counters after V188 revert; no detector behavior change.
- `V190`: rejected code probe, hoisting same-cutoff unroll env check preserved detections but regressed emit/publish and wall p95; code reverted.
- `V191`: rejected code probe, slab-row `Vec::append` drain preserved detections but regressed emit/publish and wall p95; code reverted.
- `V192`: diagnostic plus rejected code probe; per-frame counters exposed publish/join unaccounted tails, but always-serial two-range publish preserved detections while regressing p95; code reverted.
- `V193`: rejected code probe, non-slab config-gate cleanup preserved detections but did not improve p95; code reverted.
- `V194`: rejected code probe, hoisted empty-band skip preserved detections but was redundant under current bitset-default routing; code reverted.
- `V195`: rejected code probe, actual vector-slab config-gate cleanup preserved detections but worsened emit/publish and wall p95; code reverted.
- `V196`: rejected/candidate code probe, partial-heavy bitset routing gave one useful paired win but failed later proof; code reverted with V197.
- `V197`: rejected code probe, tunable partial-heavy bitset routing did not reproduce a stable p95 win; code reverted.
- `V198`: rejected env selector, current failed-local split-kind ablations all lost detections; no code changed.
- `V199`: rejected code probe, guarded-corner no-candidate early-out preserved detections but did not improve the targeted postprocess stage; code reverted.
- `V200`: diagnostic, current row-tail counters refreshed after V199; no behavior change.
- `V201`: rejected code probe, long same-cutoff row-vector slab grouping preserved detections but did not improve emit/wall p95; code reverted.
- `V202`: rejected code probe, tunable partial-heavy bitset routing repeated the old zero32 lesson and did not produce a stable wall/internal win; code reverted.
- `V203`: diagnostic, refreshed mixed-cell feature capture under current baseline; no behavior change.
- `V204`: rejected code probe, mixed16 row-vector grouping moved work shape but failed three-repeat wall/emit proof; code reverted.
- `V205`: rejected/invalid code probe, inline-hot-helper attributes were not env-gated and the A/B compared the same binary shape; code reverted.
- `V206`: rejected code probe, row-local vector-slab scratch preserved exact outputs but regressed emit/wall p95; code reverted.
- `V207`: promoted emit baseline, span16 zero-row precheck default-on preserved 1366 and improved baked emit/wall p95 versus explicit off.
- `V208`: diagnostic, current V207 emit attribution shows production p95 dominated by `trace_publish_row_emit` -> `trace_slab_cell_fill`; no behavior change.
- `V209`: rejected code probe, scalar exact span16 mask preserved 1366 but regressed wall/emit p95; code reverted.
- `V210`: rejected env sweep, existing row-emitter knobs had one-shot noise wins but no stable three-repeat improvement; no code changed.
- `V211`: rejected code probe, NEON span16 zero precheck preserved 1366 but regressed wall/emit p95; code reverted.
- `V212`: rejected env sweep, backend routing extremes lost and hybrid8/16 did not justify promotion without baked proof; no code changed.
- `V213`: rejected baked default candidate, hybrid8 default preserved 1366 but tied/slightly lost versus explicit hybrid64; default reverted.
- `V214`: rejected code probe, bitset span16 zero precheck preserved 1366 but worsened emit p95; code reverted.
- `V215`: rejected env retest, existing active-scope cell source preserved 1366 but did not reduce emit/publish enough; no code changed.
- `V216`: rejected env sweep, active-scope component filtering plus dark-count threshold kept 1366 in sweep but failed three-repeat proof badly; no code changed.
- `V217`: rejected env sweep, `FASTEDGE_DIRECT_CELL_MIN_DARK` admitted extra detections and worsened emit/wall p95; no code changed.
- `V218`: rejected code probe, opt-in row-emitter config-cache restore preserved detections but failed repeat verification; code removed.
- `V219`: rejected env probe, slab row reserve divisor 128 looked promising in sweep but failed focused five-repeat verification.
- `V220`: rejected code/env probe, fixed slab row capacity hint 32 looked promising in sweep but failed focused five-repeat verification; code removed.
- `V221`: rejected code/env probe, adaptive serial two-range publish preserved detections but worsened wall p95; code removed.
- `V222`: diagnostic, slab row reserve/capacity counters show V219/V220 wins were noise; hot tail tracks row-run/mixed-mask volume instead.
- `V223`: rejected mixed emit probes, support/solidification/dark-support variants preserved 1366 but did not produce a stable emit/wall p95 win; code removed.
- `V233`: rejected grouped same-cutoff zero precheck; code removed.
- `V234`: rejected adaptive single16 zero precheck; code removed.
- `V235`: previous promoted baseline, disables the stale V207 single16 scalar zero precheck in fast env after current retests showed a small but repeatable wall/publish improvement.
- `V246`: previous promoted baseline, disables lean pair pending by default after baked proof improved repeat median wall/emit p95 while preserving 1366 detections.
- `V252`: promoted current baseline, lowers slab bitset hybrid cutoff to 32 after baked proof improved repeat median wall/emit/publish p95 while preserving 1366 detections.

Current promoted working baseline:

- Version: `V252`.
- Worktree snapshot:
  - `/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/worktrees/eidos_v45_failed_local_split_after`
- Notes:
  - V252 is V246 plus `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32` in the fast env.
  - V246 is V235 plus `FASTEDGE_DIRECT_LEAN_PAIR_PENDING=0` in the fast env.
  - V235 is V227/default64 plus kept diagnostics, failed-local cap 64, and `FASTEDGE_V207_SPAN16_ZERO_PRECHECK=0` in the fast env.
  - The old V207 precheck is still overridable with `FASTEDGE_V207_SPAN16_ZERO_PRECHECK=1`.
  - The old lean pair pending behavior is still overridable with `FASTEDGE_DIRECT_LEAN_PAIR_PENDING=1`.
  - The old hybrid64 routing is still overridable with `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=64`.
  - Later kept diagnostics remain available, but no V180-V187 speed/default change is promoted.
  - The regular path still needs `emit_trace_cc_runs` plus `trace_publish` reduced materially to reach sub-1.5ms p95.
  - Current dirty head uses `EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE=14`, `EIDOS_ISOLATED_MIXED_CELL_SUPPORT_RANGE=12`, `EIDOS_ISOLATED_MIXED_CELL_SUPPORT_COUNT=2`, and radius 2.
  - Treat this as the current named baseline for new work until a faster, verified CM5 candidate is promoted to a later `V#`.
  - Rejected diagnostic probes remain recorded below but should not be used as the next starting point.

Current hard rule:

- Anonymous experiments are not acceptable. Any non-trivial detector path change gets a version name before CM5 testing, and the artifact directory must include that version name.
- If a probe is slower, loses detections, or fails three-run CM5 verification, it is recorded as rejected under that version and its code is reverted unless the note explicitly says instrumentation was kept.
- The promoted baseline right now is `V207`; the later code intentionally kept is diagnostic instrumentation explicitly called out in V67, V69, V70, V75, V76, V172, and V179 plus the V86 env default change, V98 row-stage env cache cleanup, V107 failed-local split-kind env cache cleanup, V108 failed-local env cache cleanup, V110 source-snap default off, V113 slab-emitter default off, V116 row-emitter dispatch env cache cleanup, V118 active-cell auto-group default 8, V123 specialized 16-bit run-entry push, and V207 span16 zero-row precheck default-on.
- Rejected versions V71 through V74 are evidence, not defaults.
- Every new non-trivial probe after V137 must be assigned `V138` or later before code changes or CM5 testing.
- Next reserved version: `V236`.

## V233 - grouped same-cutoff zero precheck

- Status: rejected; code removed.
- Code shape:
  - Adds opt-in `FASTEDGE_V233_GROUPED_ZERO_PRECHECK=1`.
  - In both slab row emitters, when a grouped same-cutoff span would call `read_same_cutoff_bits_u64_prechecked`, first scan the exact grouped byte span for any pixel `<= cutoff`.
  - If the grouped span is empty for that image row, skip the grouped NEON bit read and downstream run expansion for that row.
  - Leaves active-cell selection, grouping, emitted bits, labels, ROI, quads, decode, and postprocess unchanged.
- Why testing:
  - V207 proved the same kind of zero-row precheck is useful for single 16-wide rows.
  - V76 showed marker fallback and group-probe work are not the hot path; hot emit is same-cutoff grouped rows plus single16 rows.
  - This targets grouped zero rows without storing new mask metadata or changing the CC contract.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v233_control:' --case 'v233_grouped_zero:FASTEDGE_V233_GROUPED_ZERO_PRECHECK=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v233-grouped-zero-precheck --allow-fail`
- Local check:
  - `cargo fmt --check`
  - `cargo check -p eidos-mask --features neon,rayon`
- Result:
  - Artifact: `metrics/cm5-fastedge-runs-v233-grouped-zero-precheck/20260708T130822Z_e6f8e2257853_acb9bd8b6dfc_63beb81b2080/`
  - All six runs preserved 1366 detections.
  - Control `detect_wall` p95: 2.153836 / 1.827037 / 1.805672 ms.
  - Grouped-zero `detect_wall` p95: 1.865526 / 1.840878 / 1.862019 ms.
  - Control `emit_trace_cc_runs` p95: 1.099217 / 0.997802 / 0.938792 ms.
  - Grouped-zero `emit_trace_cc_runs` p95: 1.046246 / 1.021944 / 1.056081 ms.
- Decision:
  - Reject as a speed path. The opt-in preserved detections but did not produce a stable emit/wall win; the scalar grouped scan appears to add work on the better control repeats.
  - Do not promote to default. The opt-in code was removed; retry only if paired with upstream row evidence.

## V234 - adaptive single16 zero precheck

- Status: rejected; code removed.
- Code shape:
  - Adds opt-in `FASTEDGE_V234_SPAN16_ADAPTIVE_PRECHECK=1`.
  - In the non-bitset vector-slab single16 branch, keep V207's zero-row scalar precheck until a cell has `FASTEDGE_V234_SPAN16_ADAPTIVE_WARMUP_ROWS` consecutive nonzero precheck rows, default 3.
  - After that warmup, skip the scalar precheck for remaining rows in that active cell and go straight to the exact bitmask read. Output remains exact because the bitmask read still decides emitted runs.
  - Leaves grouped rows, bitset routing, labels, ROI, quads, decode, and postprocess unchanged.
- Why testing:
  - V207 is useful when zero rows are common, but hot mixed cells pay scalar precheck plus exact read.
  - V76 showed single16 rows dominate and mixed masks are common, so avoiding duplicate scalar scans on dense single16 cells may reduce emit without changing detections.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v234_control:' --case 'v234_adaptive:FASTEDGE_V234_SPAN16_ADAPTIVE_PRECHECK=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v234-adaptive-span16-precheck --allow-fail`
- Local check:
  - `cargo check -p eidos-mask --features neon,rayon`
- Result:
  - Opt-in artifact: `metrics/cm5-fastedge-runs-v234-adaptive-span16-precheck/20260708T131104Z_e6f8e2257853_85a85a83cabc_f7f7c14be4df/`
  - Warmup sweep artifact: `metrics/cm5-fastedge-runs-v234-adaptive-warmup-sweep/20260708T131132Z_e6f8e2257853_85a85a83cabc_f7f7c14be4df/`
  - Baked-default artifact: `metrics/cm5-fastedge-runs-v234-default-baked/20260708T131327Z_e6f8e2257853_d246ebba90aa_e7d7f8afde7e/`
  - All runs preserved 1366 detections.
  - Opt-in A/B looked promising:
    - Control `detect_wall` p95: 2.199385 / 1.991109 / 1.815555 ms.
    - Adaptive `detect_wall` p95: 1.894772 / 1.760227 / 1.788355 ms.
    - Control `emit_trace_cc_runs` p95: 1.162928 / 1.055869 / 1.026804 ms.
    - Adaptive `emit_trace_cc_runs` p95: 1.029703 / 0.925521 / 0.980794 ms.
  - Warmup sweep kept 1366; warmup 3 was best one-shot at 1.766503 ms p95, warmup 4 regressed to 2.423209 ms.
  - Baked default did not hold:
    - Default-on `detect_wall` p95: 2.029048 / 1.862422 / 1.838901 ms.
    - Explicit-off `detect_wall` p95: 1.974502 / 1.809869 / 1.907601 ms.
    - Default-on `emit_trace_cc_runs` p95: 1.095717 / 1.089794 / 0.965384 ms.
    - Explicit-off `emit_trace_cc_runs` p95: 1.081935 / 1.073091 / 1.011555 ms.
- Decision:
  - Reject. Like earlier opt-in probes, the apparent win did not survive baked-default verification.
  - Remove the default and code. The useful lesson is that late in-emitter scalar guesses are too noisy; the next attempt should move exact row evidence upstream.

## V235 - disable stale V207 span16 zero precheck

- Status: promoted.
- Code shape:
  - No source change after removing V233/V234 rejected code.
  - Set `FASTEDGE_V207_SPAN16_ZERO_PRECHECK=0` in `tools/fastedge-env`.
  - The old precheck remains available with `FASTEDGE_V207_SPAN16_ZERO_PRECHECK=1`.
- Why testing:
  - V233/V234 showed late scalar checks are noisy under the current tail.
  - V207 was promoted earlier, but current emit composition and failed-local/default caps have changed enough that disabling it may now be worth rechecking before adding a larger upstream row-min sidecar.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v235_current:' --case 'v235_no_v207:FASTEDGE_V207_SPAN16_ZERO_PRECHECK=0' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v235-v207-precheck-retest --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v235_default_baked:' --case 'v235_explicit_on:FASTEDGE_V207_SPAN16_ZERO_PRECHECK=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v235-default-baked --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v235_default_5x:' --case 'v235_explicit_on_5x:FASTEDGE_V207_SPAN16_ZERO_PRECHECK=1' --repeats 5 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v235-default-5x --allow-fail`
- Result:
  - Artifacts:
    - `metrics/cm5-fastedge-runs-v235-v207-precheck-retest/20260708T131653Z_e6f8e2257853_c0cc0129d13f_ac4f5b7eb5a6/`
    - `metrics/cm5-fastedge-runs-v235-default-baked/20260708T131807Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
    - `metrics/cm5-fastedge-runs-v235-default-baked-rev/20260708T131827Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
    - `metrics/cm5-fastedge-runs-v235-default-5x/20260708T131902Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - All runs preserved 1366 detections.
  - Initial retest was a clear opt-out win:
    - Current `detect_wall` p95: 2.118451 / 1.843428 / 1.844507 ms.
    - No-V207 `detect_wall` p95: 1.768107 / 1.782675 / 1.768690 ms.
    - Current `emit_trace_cc_runs` p95: 1.168109 / 1.000538 / 1.030427 ms.
    - No-V207 `emit_trace_cc_runs` p95: 0.904088 / 0.941604 / 0.962278 ms.
  - Baked default and reversed-order checks were noisier but did not contradict the change:
    - Six combined baked/reversed default-off wall p95 median: 1.803366 ms.
    - Six combined explicit-on wall p95 median: 1.807045 ms.
    - Six combined default-off emit p95 median: 0.964091 ms.
    - Six combined explicit-on emit p95 median: 0.978053 ms.
  - Five-repeat no-build verification favored default-off:
    - Default-off wall p95 values: 2.119277 / 1.801382 / 1.908770 / 1.805566 / 1.789204 ms; median 1.805566 ms.
    - Explicit-on wall p95 values: 1.808903 / 2.085474 / 1.866871 / 2.004253 / 1.793830 ms; median 1.866871 ms.
    - Default-off `trace_publish` p95 median: 0.653940 ms.
    - Explicit-on `trace_publish` p95 median: 0.682858 ms.
- Decision:
  - Promote as a small cleanup win. It does not reach the 1.5ms target, but it removes stale scalar precheck work that no longer helps the current tail.
  - Keep `FASTEDGE_V207_SPAN16_ZERO_PRECHECK=0` in fast env and keep the code override available for diagnostics.

## V236 - V235 backend routing retune

- Status: rejected; no source change.
- Code shape:
  - No source change after V235.
  - Sweep existing `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` under the V235 default, because disabling the V207 scalar precheck changes the relative cost of the non-bitset vector slab emitter.
  - Cases: current default64, all-bitset (`0`), lower hybrid32, and wider hybrid96/128.
- Why testing:
  - V231 all-bitset/hybrid retune was rejected before V235.
  - V235 removed scalar precheck work from the vector-slab path and changed emit/publish medians, so backend routing may have a different optimum now.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v236_default64:' --case 'v236_all_bitset:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --case 'v236_hybrid32:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32' --case 'v236_hybrid96:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=96' --case 'v236_hybrid128:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=128' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v236-v235-routing-retune --allow-fail`
- Result:
  - Artifact: `metrics/cm5-fastedge-runs-v236-v235-routing-retune/20260708T132121Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - All cases preserved 1366 detections.
  - `detect_wall` p95:
    - default64: 1.732874 ms.
    - all-bitset: 1.816514 ms.
    - hybrid32: 1.755531 ms.
    - hybrid96: 2.779980 ms.
    - hybrid128: 1.928842 ms.
  - `emit_trace_cc_runs` p95:
    - default64: 0.895343 ms.
    - all-bitset: 0.961482 ms.
    - hybrid32: 0.905567 ms.
    - hybrid96: 2.060055 ms.
    - hybrid128: 1.074520 ms.
- Decision:
  - Reject. Under V235, current default64 remains the best routing shape in this sweep.
  - Keep `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=64`.

## V237 - V235 single16 exact zero-density diagnostic

- Status: completed diagnostic.
- Code shape:
  - No source change after V235/V236.
  - Run V235 with row-stage and emit-detail profiling so `trace_emit_single16_zero_masks`, `trace_emit_single16_full_masks`, and `trace_emit_single16_mixed_masks` reflect exact bitmask reads with the V207 scalar precheck disabled.
- Why testing:
  - Before adding a broad row-min sidecar, quantify whether exact single16 zero rows are common enough in the current V235 path to justify upstream row evidence.
  - V236 showed routing cannot buy this cheaply; this diagnostic checks whether skip density exists at all.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v237_v235_emit_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v237-v235-single16-density --allow-fail`
- Result:
  - Artifact: `metrics/cm5-fastedge-runs-v237-v235-single16-density/20260708T132216Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - Preserved 1366 detections.
  - Profiled `detect_wall` p95: 2.078080 ms.
  - Profiled `emit_trace_cc_runs` p95: 1.168109 ms.
  - Profiled `trace_publish_row_emit` p95: 0.439 ms.
  - Exact emit counters across 78 frames:
    - `trace_emit_single_bitmask16_rows`: 634848 total.
    - `trace_emit_single16_zero_masks`: 163317 total, 25.7%.
    - `trace_emit_single16_full_masks`: 95695 total, 15.1%.
    - `trace_emit_single16_mixed_masks`: 375836 total, 59.2%.
    - `trace_emit_grouped_mask_rows`: 263200 total.
    - `trace_emit_grouped_zero_masks`: 61175 total, 23.2%.
    - `trace_emit_grouped_full_masks`: 48414 total, 18.4%.
    - `trace_emit_grouped_mixed_masks`: 153611 total, 58.4%.
    - `trace_emit_row_runs`: 412296 total.
  - Hot frames by exact single16 rows/zero rows include `j2`, `j3`, `j5`, `cap010`, `cap002`, `cap012`, `cap011`, `j4`, `cap004`, and `cap001`.
- Decision:
  - Diagnostic only.
  - There is real zero-row density, but mixed rows dominate. This explains why V207/V233 scalar prechecks were not stable wins: they add a second scan on the majority mixed/full path.
  - A row-min sidecar remains plausible only if the row evidence is produced while doing existing upstream stats work; recomputing it inside emit is not justified.

## V238 - V235 split-band retune

- Status: rejected; no source change.
- Code shape:
  - No source change after V235/V237.
  - Sweep existing `FASTEDGE_DIRECT_SPLIT_BANDS` values 2, 4, and 8 under the V235 default.
- Why testing:
  - V237 still shows publish/emit spikes, and V235 changed non-bitset emit cost.
  - Older split-band results predate the V235 no-precheck baseline, so retest before adding broader row-min sidecar plumbing.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v238_split2:' --case 'v238_split4:FASTEDGE_DIRECT_SPLIT_BANDS=4' --case 'v238_split8:FASTEDGE_DIRECT_SPLIT_BANDS=8' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v238-v235-split-band-retune --allow-fail`
- Result:
  - Artifact: `metrics/cm5-fastedge-runs-v238-v235-split-band-retune/20260708T132359Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - `v238_split2`: 1366 detections, `detect_wall` p95 1.734072 ms.
  - `v238_split4`: 1366 detections, `detect_wall` p95 2.467154 ms.
  - `v238_split8`: 0 detections, `detect_wall` p95 2.166714 ms.
- Decision:
  - Reject. Keep `FASTEDGE_DIRECT_SPLIT_BANDS=2`.
  - Split4 is slower under V235 and split8 remains invalid for this path.

## V239 - V235 ROI pad retest

- Status: rejected; no source change.
- Code shape:
  - No source change after V235.
  - Retest existing `FASTEDGE_DIRECT_TRACE_ROI_PAD` values 12 and 8 against default 16.
- Why testing:
  - V226 found smaller pad output-safe but timing-unstable before V235.
  - V235 changed the emit/publish baseline, and ROI/decode still contribute ~0.45-0.50 ms combined p95, so a cheap output-safe ROI retune is worth one current check.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v239_pad16:' --case 'v239_pad12:FASTEDGE_DIRECT_TRACE_ROI_PAD=12' --case 'v239_pad8:FASTEDGE_DIRECT_TRACE_ROI_PAD=8' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v239-v235-roi-pad-retune --allow-fail`
- Result:
  - Artifact: `metrics/cm5-fastedge-runs-v239-v235-roi-pad-retune/20260708T132500Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - All cases preserved 1366 detections.
  - `v239_pad16`: `detect_wall` p95 1.747639 ms, `roi_quads` p95 0.185523 ms, `decode_post` p95 0.277128 ms.
  - `v239_pad12`: `detect_wall` p95 2.189707 ms, `roi_quads` p95 0.190974 ms, `decode_post` p95 0.292420 ms.
  - `v239_pad8`: `detect_wall` p95 1.932244 ms, `roi_quads` p95 0.179754 ms, `decode_post` p95 0.277263 ms.
- Decision:
  - Reject. Smaller ROI pad remains output-safe but timing-unstable/worse under V235.
  - Keep `FASTEDGE_DIRECT_TRACE_ROI_PAD=16`.

## V240 - V235 failed-local cap retune

- Status: rejected; no source change.
- Code shape:
  - No source change after V235.
  - Retest failed-local caps under the current V235 baseline:
    - `FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS` at 16, 24, 48.
    - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_OUTPUT_PER_SOURCE=4`.
    - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE=24`.
- Why testing:
  - V228/V45 cap sweeps predate V235 and current decode/corner path.
  - Decode still contributes about 0.27-0.30 ms p95, and failed-local construction is the main decode-side work that might be capped without changing the primary path.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v240_default:' --case 'v240_local16:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS=16' --case 'v240_local24:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS=24' --case 'v240_local48:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS=48' --case 'v240_split_out4:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_OUTPUT_PER_SOURCE=4' --case 'v240_split_attempt24:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE=24' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v240-v235-failed-local-cap-retune --allow-fail`
- Result:
  - Artifact: `metrics/cm5-fastedge-runs-v240-v235-failed-local-cap-retune/20260708T132717Z_e6f8e2257853_1011fbe6f460_edb00fe13f08/`
  - `v240_default`: 1366 detections, `detect_wall` p95 1.739507 ms, `decode_post` p95 0.279850 ms.
  - `v240_local16`: 1366 detections, `detect_wall` p95 1.843481 ms, `decode_post` p95 0.287308 ms.
  - `v240_local24`: 1366 detections, `detect_wall` p95 1.759803 ms, `decode_post` p95 0.290565 ms.
  - `v240_local48`: 1366 detections, `detect_wall` p95 1.797365 ms, `decode_post` p95 0.282431 ms.
  - `v240_split_out4`: 1366 detections, `detect_wall` p95 2.212805 ms, `decode_post` p95 0.278979 ms.
  - `v240_split_attempt24`: 1362 detections, `detect_wall` p95 1.755659 ms, `decode_post` p95 0.267204 ms.
  - Lower split attempts reduced failed-local filter/split build p95 but lost 4 detections.
- Decision:
  - Reject. No cap variant preserved 1366 while improving wall p95 under V235.
  - Keep failed-local defaults: local max 64, split output 6, split attempts 40.

## V232 - vector-slab row context cache

- Status: rejected; code removed.
- Code shape:
  - Adds opt-in `FASTEDGE_V232_SLAB_ROW_CONTEXT_CACHE=1`.
  - In `emit_threshold_active_cell_slab_run_entries`, precomputes per-band row `y` and `row_base` for bands up to 64 rows and uses those cached values in full-cell, grouped, and single-cell vector-slab loops.
  - Does not change active-cell selection, bit readers, pending merge, run push, bitset routing, or downstream decode.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v232-slab-row-context-cache/20260708T130026Z_e6f8e2257853_70c43b4c94ae_024344558030/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v232_control:' --case 'v232_rowctx:FASTEDGE_V232_SLAB_ROW_CONTEXT_CACHE=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v232-slab-row-context-cache --allow-fail`
- Result:
  - Preserved 1366 detections.
  - Control p95: 1.801101 / 1.794420 / 1.856073 ms.
  - Row-context p95: 1.960904 / 1.802370 / 2.181779 ms.
- Decision:
  - Reject. Hoisting row addressing is output-safe but worsens wall p95 and does not solve the emit/publish tail.

## V231 - default64 hybrid cutoff retest

- Status: rejected.
- Code shape:
  - No source change after V227. Retest existing `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` on the default64 baseline.
  - Cases: current 64, lower cutoffs 48 and 32, plus 0/all-bitset routing.
  - This revisits older rejected hybrid routing only because V227 changed the current tail and V229/V230 show the row emitter remains the bottleneck.
- CM5 artifacts:
  - `metrics/cm5-fastedge-runs-v231-hybrid-cutoff-retest/20260708T125523Z_e6f8e2257853_c0cc0129d13f_ac4f5b7eb5a6/`
  - `metrics/cm5-fastedge-runs-v231-hybrid-cutoff-verify/20260708T125538Z_e6f8e2257853_c0cc0129d13f_ac4f5b7eb5a6/`
  - `metrics/cm5-fastedge-runs-v231-all-bitset-baked/20260708T125703Z_e6f8e2257853_1dc864910823_c37d4cd523bf/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v231_default64:' --case 'v231_hybrid48:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=48' --case 'v231_hybrid32:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32' --case 'v231_all_bitset:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v231-hybrid-cutoff-retest --allow-fail`
- Result:
  - Sweep preserved 1366 for current64, hybrid48, hybrid32, and all-bitset.
  - Three-repeat no-upload verify preserved 1366 and looked promising for all-bitset:
    - default64 p95: 1.813813 / 1.972688 / 1.978331 ms.
    - all-bitset p95: 1.831899 / 1.852664 / 1.776420 ms.
    - all-bitset reduced `emit_trace_cc_runs` p95 to 0.973363 / 0.975612 / 0.948350 ms.
  - Baked default all-bitset did not hold:
    - baked all-bitset p95: 2.093275 / 1.750196 / 1.821162 ms.
    - explicit64 p95 in same binary: 1.791600 / 1.852542 / 1.852103 ms.
- Decision:
  - Reject. Keep `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=64` as the default.
  - Lesson: all-bitset can reduce the emit/publish stage in some runs but is still not a stable baked default.

## V230 - default64 row-stage profile

- Status: diagnostic.
- Code shape:
  - No source change after V227. Profile current default64 with row-stage timers only.
  - Env: `FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1`.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v230-default64-rowstage/20260708T125359Z_e6f8e2257853_c0cc0129d13f_ac4f5b7eb5a6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v230_rowstage_default64:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v230-default64-rowstage --allow-fail`
- Result:
  - Detections: 1366.
  - `detect_wall` p95: 2.059083 ms under row-stage profiling.
  - `emit_trace_cc_runs` p95: 1.211059 ms.
  - `trace_publish` p95: 0.874147 ms.
  - `trace_publish_row_emit` p95: 0.500008 ms; `trace_publish_row_label` p95: 0.096217 ms.
  - `trace_publish_unaccounted` p95: 0.267992 ms, with `c9`, `c1`, and `n23` showing large scheduling/wait-like gaps.
- Decision:
  - Diagnostic only. Confirms two current tail modes: real row emission on hot frames such as `j2`/`cap001`, and occasional outer publish gaps on smaller frames.

## V229 - default64 row-stage/detail profile

- Status: diagnostic.
- Code shape:
  - No source change after V227. Profile current default64 with row-stage, emit-detail, and slab-fill detail timers.
  - Env: `FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1`.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v229-default64-profile/20260708T125238Z_e6f8e2257853_c0cc0129d13f_ac4f5b7eb5a6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v229_profile_default64:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v229-default64-profile --allow-fail`
- Result:
  - Detections: 1366.
  - Intrusive `detect_wall` p95: 5.055832 ms.
  - Intrusive `emit_trace_cc_runs` p95: 4.234008 ms.
  - Intrusive `trace_publish` p95: 3.918656 ms.
  - `trace_publish_row_emit` p95: 3.697927 ms; `trace_slab_cell_fill` p95: 3.633428 ms.
  - `trace_slab_bit_read` p95: 0.570612 ms; `trace_slab_run_push` p95: 0.482874 ms; `trace_slab_cell_fill_unaccounted` p95: 1.896337 ms.
  - Hot frames by emit include `j2`, `cap014`, `j3`, `cap002`, `j5`, `cap004`, `j4`, `g5-cap003`, `j1`, and `cap001`.
- Decision:
  - Diagnostic only. Full detail timers are too intrusive for absolute speed comparison, but the shape again points at row emission/publish rather than decode.

## V228 - failed-local lower-cap sweep

- Status: rejected.
- Code shape:
  - No source change after V227. Sweep lower `FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS` values against the new default64 binary.
  - Cases: cap16, cap24, cap48.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v228-failed-local-lower-cap-sweep/20260708T125100Z_e6f8e2257853_c0cc0129d13f_ac4f5b7eb5a6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v228_default64:' --case 'v228_max16:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS=16' --case 'v228_max24:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS=24' --case 'v228_max48:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS=48' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v228-failed-local-lower-cap-sweep --allow-fail`
- Result:
  - All lower caps preserved 1366 in the one-repeat sweep.
  - Default64 p95: 1.807102 ms.
  - Max16 p95: 1.825786 ms.
  - Max24 p95: 1.861672 ms.
  - Max48 p95: 1.826771 ms.
- Decision:
  - Reject lower caps for now. Keep V227 default64.

## V227 - failed-local cost/detection sweep

- Status: promoted.
- Code shape:
  - No source change. Sweep existing failed-local controls to quantify which part of decode/post is paying for detections.
  - Cases: disable local search, cap local variants at 32, cap at 64.
- CM5 artifacts:
  - `metrics/cm5-fastedge-runs-v227-failed-local-sweep/20260708T124738Z_e6f8e2257853_616e385275d0_69ccfb7c5655/`
  - `metrics/cm5-fastedge-runs-v227-failed-local-cap-verify/20260708T124754Z_e6f8e2257853_616e385275d0_69ccfb7c5655/`
  - `metrics/cm5-fastedge-runs-v227-default64-baked/20260708T125020Z_e6f8e2257853_c0cc0129d13f_ac4f5b7eb5a6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v227_control:' --case 'v227_no_failed_local:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_SEARCH=0' --case 'v227_max32:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS=32' --case 'v227_max64:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS=64' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v227-failed-local-sweep --allow-fail`
- Result:
  - Disabling failed-local preserved speed but lost detections: 1332 total, so failed-local is required.
  - Cap32 and cap64 both preserved 1366 in sweep and verify.
  - Cap64 verify p95s: 1.753872 / 1.876006 / 1.821586 ms.
  - Baked default64 p95s: 1.834816 / 1.795330 / 1.800447 ms.
  - Explicit96 in the same baked binary p95s: 1.938484 / 1.913542 / 2.363535 ms.
- Decision:
  - Promote max64 as the new default in `tools/fastedge-env/src/lib.rs`.
  - This is not enough for the 1.5 ms goal, but it is a real tail reduction while preserving 1366 detections.

## V226 - trace ROI pad retest

- Status: rejected.
- Code shape:
  - No source change. Sweep existing `FASTEDGE_DIRECT_TRACE_ROI_PAD` below the current default 16.
  - Hypothesis: if the current quads/corners are already padded enough, smaller trace ROIs may reduce ROI/decode work without changing the 1366 detection set.
- CM5 artifacts:
  - `metrics/cm5-fastedge-runs-v226-roi-pad-sweep/20260708T124628Z_e6f8e2257853_616e385275d0_69ccfb7c5655/`
  - `metrics/cm5-fastedge-runs-v226-roi-pad12-verify/20260708T124641Z_e6f8e2257853_616e385275d0_69ccfb7c5655/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v226_control:' --case 'v226_pad12:FASTEDGE_DIRECT_TRACE_ROI_PAD=12' --case 'v226_pad8:FASTEDGE_DIRECT_TRACE_ROI_PAD=8' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v226-roi-pad-sweep --allow-fail`
- Result:
  - Pad12 and pad8 preserved 1366 detections in the sweep.
  - Pad12 one-repeat looked promising: control `detect_wall` p95 2.158254 ms, pad12 1.916288 ms.
  - Pad12 verification did not hold: control 1.839982 / 1.797204 / 1.867421 ms, pad12 1.944190 / 1.766334 / 2.049206 ms.
- Decision:
  - Reject. Smaller ROI padding is output-safe in this sample but not a stable timing win.

## V225 - skip run mask pixel counting retest

- Status: rejected.
- Code shape:
  - No source change. Retests existing `FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1` on the current V207/V224-code binary.
  - Hypothesis: if mask pixel totals are not used for downstream geometry on this path, avoiding per-run `count_ones` and pixel accumulation may cut emit/publish work with exact detections.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v225-skip-pixel-counts/20260708T124551Z_e6f8e2257853_616e385275d0_69ccfb7c5655/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v225_control:' --case 'v225_skip_pixels:FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v225-skip-pixel-counts --allow-fail`
- Result:
  - Preserved 1366 detections.
  - Control `detect_wall` p95: 1.802380 / 1.793859 / 2.001723 ms.
  - Skip-pixels `detect_wall` p95: 1.808750 / 1.763800 / 2.036330 ms.
  - Skip-pixels did not reliably improve emit or wall and worsened one tail.
- Decision:
  - Reject. Pixel count bookkeeping is not a stable win under the current path.

## V224 - fixed eight-row vector-slab emitter

- Status: rejected; code remains temporarily for follow-up comparison until cleanup.
- Code shape:
  - Adds opt-in `FASTEDGE_V224_SLAB_FIXED8=1`.
  - For the regular row-vector slab emitter only when `row_count == 8` and no support filter is active, routes through a fixed eight-row helper.
  - The helper keeps the same active-cell traversal, bit readers, grouping decisions, pending-merge semantics, run-push helpers, and bulk-drain behavior, but uses local eight-row pending slots and a fixed row slice instead of the generic dynamic pending vector.
- CM5 artifacts:
  - `metrics/cm5-fastedge-runs-v224-fixed8-slab/20260708T124232Z_e6f8e2257853_c2b03055d68a_d7eaecc4deba/`
  - `metrics/cm5-fastedge-runs-v224-fixed8-slab-b/20260708T124418Z_e6f8e2257853_616e385275d0_69ccfb7c5655/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v224_control:' --case 'v224_fixed8_slab:FASTEDGE_V224_SLAB_FIXED8=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v224-fixed8-slab --allow-fail`
- Result:
  - Both A/Bs preserved 1366 detections and identical ROI counts.
  - Corrected V224-B control `detect_wall` p95: 1.818281 / 1.799887 / 1.789110 ms.
  - Corrected V224-B fixed8 `detect_wall` p95: 1.777552 / 1.798688 / 1.820881 ms.
  - Corrected V224-B control `emit_trace_cc_runs` p95: 1.069728 / 0.949660 / 0.987729 ms.
  - Corrected V224-B fixed8 `emit_trace_cc_runs` p95: 1.102925 / 1.004876 / 0.984712 ms.
- Decision:
  - Reject. It is output-identical but does not reliably reduce the target emit/publish tail.
  - Lesson: local fixed-eight pending/indexing overhead is not the dominant cost under the current bitset/hybrid routing.

## V223 - mixed emit pruning probes

- Status: rejected; code removed. Existing env-only probes changed no source.
- Shape:
  - Tested existing active-cell support filtering (`FASTEDGE_CACHED_ACTIVE_CELL_SUPPORT_FILTER`) to remove isolated active cells before emit.
  - Tested existing dense partial-row solidification (`FASTEDGE_CACHED_THRESHOLD_SOLID_PARTIAL_ROW_MIN_ONES`) to trade dense mixed rows for fewer row fragments.
  - Added and then removed an opt-in grouped same-cutoff zero precheck (`FASTEDGE_V223_GROUP_ZERO_PRECHECK=1`).
  - Added and then removed an opt-in dark-aware isolated mixed-cell support predicate (`FASTEDGE_V223_DARK_MIXED_SUPPORT=1`).
- Why testing:
  - V222 showed the p95 tail tracks `trace_emit_slab_vec_row_runs`, `trace_emit_raw_mixed_masks`, and active-cell volume, not slab row capacity.
  - The goal was to remove dead/mixed work before or inside `emit_threshold_active_cell_slab_run_entries` without changing the 1366 detection set.
- CM5 artifacts:
  - Active-cell support sweep:
    - `metrics/cm5-fastedge-runs-v223-support-filter-sweep/20260708T122232Z_e6f8e2257853_c1d90da31149_2c48ab3a223e/`
  - Dense partial-row solidification sweep and proof:
    - `metrics/cm5-fastedge-runs-v223-solid-partial-sweep/20260708T122348Z_e6f8e2257853_c1d90da31149_2c48ab3a223e/`
    - `metrics/cm5-fastedge-runs-v223-solid-partial-verify/20260708T122414Z_e6f8e2257853_c1d90da31149_2c48ab3a223e/`
  - Grouped same-cutoff zero precheck proof:
    - `metrics/cm5-fastedge-runs-v223-group-zero-precheck/20260708T122750Z_e6f8e2257853_e8608270e8af_649ec5533f7e/`
  - Dark-aware isolated mixed support smoke/tune/proofs:
    - `metrics/cm5-fastedge-runs-v223-dark-mixed-support-smoke/20260708T123042Z_e6f8e2257853_7a20abc401c8_cae84a727fab/`
    - `metrics/cm5-fastedge-runs-v223-dark-mixed-support-verify/20260708T123104Z_e6f8e2257853_7a20abc401c8_cae84a727fab/`
    - `metrics/cm5-fastedge-runs-v223-dark-mixed-support-tune/20260708T123146Z_e6f8e2257853_7a20abc401c8_cae84a727fab/`
    - `metrics/cm5-fastedge-runs-v223-dark-min16-verify/20260708T123216Z_e6f8e2257853_7a20abc401c8_cae84a727fab/`
    - `metrics/cm5-fastedge-runs-v223-dark-count3-verify/20260708T123258Z_e6f8e2257853_7a20abc401c8_cae84a727fab/`
- Results:
  - `FASTEDGE_CACHED_ACTIVE_CELL_SUPPORT_FILTER=1` preserved 1366 and reduced average wall time, but p95/max spiked badly:
    - control wall p95 2.032616 ms; support filter p95 2.233403 ms, max 4.880555 ms.
  - Dense partial-row solidification preserved 1366 but failed repeat proof:
    - control mean wall p95 2.015348 ms; partial8 mean 1.988504 ms but mean `emit_trace_cc_runs` worsened 1.127976 -> 1.147256 ms.
    - partial10 mean wall p95 2.097587 ms and mean emit 1.207734 ms.
  - Grouped zero precheck preserved 1366 but regressed repeat proof:
    - control mean wall p95 1.801765 ms; precheck mean 1.988776 ms.
    - control mean `emit_trace_cc_runs` 1.007399 ms; precheck mean 1.113249 ms.
  - Dark-aware mixed support preserved 1366 and reduced CC shape, but did not give a stable emit/wall win:
    - plain dark support proof: CC runs 412296 -> 411123 and labels 23678 -> 23321, but wall p95 mean 1.887233 -> 1.917016 ms.
    - `dark_min16` proof: CC runs 412296 -> 410880 and labels 23678 -> 23263; wall p95 mean improved slightly 1.885777 -> 1.860405 ms, but mean `emit_trace_cc_runs` worsened 0.986781 -> 1.020898 ms.
    - `dark_count3` proof: CC runs 412296 -> 409776 and labels 23678 -> 23050, but wall p95 mean worsened 1.989413 -> 2.049160 ms and mean emit worsened 1.044471 -> 1.098097 ms.
- Decision:
  - Reject V223 as a baseline. The family proves selector-side pruning can reduce CC/run shape while preserving detections, but these predicates are too weak/noisy and sometimes move cost into ROI/decode/post instead of reliably cutting emit.
  - Next work should not add another broad support predicate. It needs tighter attribution for which pruned cells become discarded CC/ROI work versus real candidate support, or a direct structural replacement for the row-vector slab emitter.

## V222 - slab row capacity pressure counters

- Status: diagnostic complete; counters kept for now.
- Shape:
  - Adds profiling-gated counters to `ThresholdActiveCellBandRunEmitProfile` for the row-vector slab emitter:
    - `trace_emit_slab_vec_row_capacity_hint_total`
    - `trace_emit_slab_vec_row_capacity_hint_max`
    - `trace_emit_slab_vec_row_reserve_rows`
    - `trace_emit_slab_vec_row_reserve_extra`
    - `trace_emit_slab_vec_row_capacity_growth_rows`
    - `trace_emit_slab_vec_row_capacity_growth_extra`
  - Exports those counters through `summary.csv` and `timing_stats.csv`.
  - Normal, unprofiled detector behavior is unchanged; the counters only do meaningful work when the existing row-stage/emit profile path is enabled.
- Why testing:
  - V219/V220 showed slab row reserve/capacity policy can produce large sweep wins but failed focused verification with p95 spikes.
  - The missing data is whether slow frames are caused by initial over-reserve/cache pressure, hot-loop capacity growth/reallocation, or unrelated row-fill work.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v222_capacity_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v222-slab-capacity-profile --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v222-slab-capacity-profile/20260708T121659Z_e6f8e2257853_4493b202496d_2c48ab3a223e/`
- Result:
  - Preserved 1366 detections, `trace_roi_avg=21.936`, `trace_roi_max=43`.
  - Wall p95: 1.962008 ms; `emit_trace_cc_runs` p95: 1.149007 ms; `trace_publish` p95: 0.844508 ms; `trace_slab_cell_fill` p95: 0.459228 ms.
  - Capacity findings:
    - `trace_emit_slab_vec_row_capacity_hint_max` was 16 for every frame, so `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV` had no meaningful lever in the current hot vector-slab route.
    - Capacity growth was rare and weakly correlated with tail timing: Pearson with `emit_trace_cc_runs` was about 0.316 for growth rows and 0.332 for growth extra.
    - Reserve rows were essentially irrelevant: Pearson with `emit_trace_cc_runs` about 0.140.
  - Actual tail correlations against `emit_trace_cc_runs`:
    - `trace_emit_slab_vec_row_runs`: 0.924.
    - `trace_emit_raw_mixed_masks`: 0.915.
    - `trace_emit_single_bitmask16_rows`: 0.876.
    - `trace_emit_slab_vec_active_cells`: 0.850.
    - `trace_emit_raw_zero_masks`: 0.841.
  - Worst emit frames:
    - `j2`: `emit_trace_cc_runs=1769.685 us`, `trace_slab_cell_fill=628.095 us`, row runs 14187, mixed masks 16964, capacity growth 4 rows / 128 extra.
    - `j1`: `emit_trace_cc_runs=1383.056 us`, row runs 9465, mixed masks 12056, capacity growth 32 rows / 512 extra.
    - `cap001`: `emit_trace_cc_runs=1234.500 us`, row runs 10399, mixed masks 15597, capacity growth 16 rows / 256 extra.
- Decision:
  - Stop pursuing slab row reserve/capacity policy as the next speed lever.
  - V223 should target emitted row-run/mixed-mask volume or active-cell coverage directly, especially on `j2`, `j1`, and `cap001`.

## V221 - adaptive serial two-range publish

- Status: rejected code/env probe; code removed.
- Shape:
  - Add opt-in `FASTEDGE_V221_SERIAL_TWO_RANGE_MAX_ACTIVE_CELLS=<N>`.
  - When `cell_keep` is present and its active count is at most `N`, run the two range emitters serially instead of through `rayon::join`.
  - Output shape should be unchanged; this only changes scheduling for low-active scoped frames.
- Why testing:
  - V192 proved unconditional serial publish is too broad.
  - Prior per-image attribution showed a second tail mode where small-ish frames spent time in publish scheduling/unaccounted time rather than row emit itself.
  - This tests the narrow version: avoid parallel scheduling only when the scoped active-cell count says the frame is small enough.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v221_control:' --case 'v221_serial600:FASTEDGE_V221_SERIAL_TWO_RANGE_MAX_ACTIVE_CELLS=600' --case 'v221_serial800:FASTEDGE_V221_SERIAL_TWO_RANGE_MAX_ACTIVE_CELLS=800' --case 'v221_serial1000:FASTEDGE_V221_SERIAL_TWO_RANGE_MAX_ACTIVE_CELLS=1000' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v221-adaptive-serial-publish --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v221-adaptive-serial-publish/20260708T121028Z_e6f8e2257853_a0bbccd621f7_749f7b708390/`
- Result:
  - All cases preserved 1366 detections and unchanged ROI counts.
  - Wall-p95 means:
    - control: 1.911377 ms.
    - serial600: 2.108424 ms.
    - serial800: 1.976158 ms.
    - serial1000: 1.997042 ms.
- Decision:
  - Reject. The adaptive active-count gate did not isolate a winning small-frame serial path; serial600 in particular introduced a 2.659618 ms p95 spike.

## V220 - fixed slab row capacity hint

- Status: rejected code/env probe; code removed.
- Shape:
  - Add opt-in `FASTEDGE_V220_SLAB_ROW_CAP_HINT=<N>`.
  - When nonzero, use that fixed per-row `slab_rows` reserve hint instead of `max(active_cells / FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV, 16)`.
  - This affects only temporary row-vector capacity reservation in `emit_threshold_active_cell_slab_run_entries`; run contents and detection behavior should remain unchanged.
- Why testing:
  - V219 showed that reducing the capacity hint can produce large wall-p95 wins, but the divisor-only shape sometimes under-reserves and creates realloc/tail spikes.
  - A fixed hint directly tests the reserve/cache-pressure hypothesis with a middle ground between the current high active-cell-derived hint and div128's minimum-16 hint.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v220_control:' --case 'v220_cap24:FASTEDGE_V220_SLAB_ROW_CAP_HINT=24' --case 'v220_cap32:FASTEDGE_V220_SLAB_ROW_CAP_HINT=32' --case 'v220_cap48:FASTEDGE_V220_SLAB_ROW_CAP_HINT=48' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v220-fixed-slab-row-cap --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v220_verify_control:' --case 'v220_verify_cap32:FASTEDGE_V220_SLAB_ROW_CAP_HINT=32' --repeats 5 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v220-fixed-cap32-verify --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v220-fixed-slab-row-cap/20260708T120643Z_e6f8e2257853_0ae6d3a55d69_f8c26c3cac03/`
  - `metrics/cm5-fastedge-runs-v220-fixed-cap32-verify/20260708T120708Z_e6f8e2257853_0ae6d3a55d69_f8c26c3cac03/`
- Result:
  - All cases preserved 1366 detections and unchanged ROI counts.
  - Sweep wall-p95 means:
    - control: 1.984920 ms.
    - cap24: 1.954837 ms.
    - cap32: 1.829713 ms.
    - cap48: 1.880927 ms.
  - Focused cap32 verification failed:
    - control wall-p95 mean: 1.915667 ms.
    - cap32 wall-p95 mean: 2.123628 ms.
- Decision:
  - Reject. The fixed middle-ground hint improved the sweep but did not survive focused proof; do not promote reserve-policy changes from this family without stronger per-image evidence.

## V218 - restore row-emitter config-cache use

- Status: rejected code probe; code removed.
- Shape:
  - Add opt-in `FASTEDGE_V218_CONFIG_CACHE=1`.
  - When enabled, use the already-built `ThresholdActiveCellRowRunEmitConfig` fields `auto_group_max` and `group_same_cutoff` in the plain row emitter, row-entry emitter, and vector slab emitter.
  - This restores the V116/V119 intent where row-emitter dispatch decisions are cached once in `with_env_gates` rather than re-read from env helper functions inside emitter setup.
  - Intended behavior is unchanged: the config fields are populated from the same env/default values before dispatch.
- Why testing:
  - V208 attribution says production p95 is dominated by `trace_publish_row_emit` -> `trace_slab_cell_fill`, and the remaining bucket looks like loop/control overhead as much as bit reading.
  - Current inspection showed the vector slab emitter still re-read the same cached helpers locally even though the config already carries those values.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v218_control:' --case 'v218_config_cache:FASTEDGE_V218_CONFIG_CACHE=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v218-config-cache --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v218_verify_control:' --case 'v218_verify_config_cache:FASTEDGE_V218_CONFIG_CACHE=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v218-config-cache-verify --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v218-config-cache/20260708T120158Z_e6f8e2257853_3023229e86a6_97fa0ef2a592/`
  - `metrics/cm5-fastedge-runs-v218-config-cache-verify/20260708T120311Z_e6f8e2257853_3023229e86a6_97fa0ef2a592/`
- Result:
  - All runs preserved 1366 detections and unchanged ROI counts.
  - First A/B wall p95 mean improved from 2.142614 ms to 2.043850 ms.
  - Verification did not hold: control wall p95 mean 2.117671 ms, config-cache mean 2.128850 ms, with a 2.460974 ms candidate spike.
- Decision:
  - Reject. The opt-in changed no detections but failed repeat verification and did not reliably reduce `emit_trace_cc_runs` p95.

## V219 - slab row reserve divisor retune

- Status: rejected env probe; no source behavior change.
- Shape:
  - Retested `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32/64/128` under the current V207 baseline.
- CM5 commands:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v219_control:' --case 'v219_row_cap_div32:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32' --case 'v219_row_cap_div64:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=64' --case 'v219_row_cap_div128:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=128' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v219-row-cap-retune --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v219_verify_control:' --case 'v219_verify_row_cap_div128:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=128' --repeats 5 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v219-row-cap-div128-verify --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v219-row-cap-retune/20260708T120333Z_e6f8e2257853_3023229e86a6_97fa0ef2a592/`
  - `metrics/cm5-fastedge-runs-v219-row-cap-div128-verify/20260708T120401Z_e6f8e2257853_3023229e86a6_97fa0ef2a592/`
- Result:
  - All cases preserved 1366 detections and unchanged ROI counts.
  - Sweep wall-p95 means:
    - control: 2.069300 ms.
    - div32: 2.256774 ms.
    - div64: 2.025882 ms.
    - div128: 1.909013 ms.
  - Focused div128 verification failed to hold:
    - control wall-p95 mean: 1.977567 ms.
    - div128 wall-p95 mean: 1.986515 ms.
- Decision:
  - Reject divisor-only retune. The sweep suggests reserve pressure is real, but div128 under-reserves often enough to create p95 spikes. V220 should test a fixed middle-ground row capacity hint instead.

## V217 - direct cell minimum dark-count gate

- Status: rejected env sweep; no code changed.
- Shape:
  - Tested the existing normal-selection dark-count gate without the separate active-scope source:
    - `FASTEDGE_DIRECT_CELL_MIN_DARK=2`
    - `FASTEDGE_DIRECT_CELL_MIN_DARK=3`
    - `FASTEDGE_DIRECT_CELL_MIN_DARK=4`
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v217_control:' --case 'v217_cell_min_dark2:FASTEDGE_DIRECT_CELL_MIN_DARK=2' --case 'v217_cell_min_dark3:FASTEDGE_DIRECT_CELL_MIN_DARK=3' --case 'v217_cell_min_dark4:FASTEDGE_DIRECT_CELL_MIN_DARK=4' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v217-cell-min-dark --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v217-cell-min-dark/20260708T113252Z_e6f8e2257853_8d2d5feb068a_db59cb5423fe/`
- Result:
  - Control detections: 1366.
  - `CELL_MIN_DARK=2`: 1371 detections, mean wall p95 2.105934 ms, mean `emit_trace_cc_runs` p95 1.239105 ms.
  - `CELL_MIN_DARK=3`: 1372 detections, mean wall p95 2.239527 ms, mean `emit_trace_cc_runs` p95 1.315364 ms.
  - `CELL_MIN_DARK=4`: 1371 detections, mean wall p95 2.142582 ms, mean `emit_trace_cc_runs` p95 1.242873 ms.
  - Control mean wall p95: 2.028936 ms; control mean `emit_trace_cc_runs` p95: 1.097516 ms.
- Decision:
  - Reject. This is not a safe dead-work rejector on the current detector. It changes candidate shape, admits extra detections, and increases emit/publish cost.

## V216 - active-scope component-filter sweep

- Status: rejected env sweep; no code changed.
- Shape:
  - Started from `FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1`.
  - Swept:
    - `FASTEDGE_DIRECT_TRACE_ROW_SPAN_COMPONENT_FILTER=1`
    - component filter plus `FASTEDGE_DIRECT_TRACE_ROW_SPAN_COMPONENT_PAD_CELLS=1`
    - `FASTEDGE_DIRECT_TRACE_ROW_SPAN_MIN_DARK_PIXELS=2`
    - `FASTEDGE_DIRECT_TRACE_ROW_SPAN_MIN_DARK_PIXELS=3`
    - component filter plus `FASTEDGE_DIRECT_TRACE_ROW_SPAN_MIN_DARK_PIXELS=2`
- CM5 commands:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v216_control:' --case 'v216_scope_filter:FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_TRACE_ROW_SPAN_COMPONENT_FILTER=1' --case 'v216_scope_filter_pad1:FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_TRACE_ROW_SPAN_COMPONENT_FILTER=1,FASTEDGE_DIRECT_TRACE_ROW_SPAN_COMPONENT_PAD_CELLS=1' --case 'v216_scope_min2:FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_TRACE_ROW_SPAN_MIN_DARK_PIXELS=2' --case 'v216_scope_min3:FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_TRACE_ROW_SPAN_MIN_DARK_PIXELS=3' --case 'v216_scope_filter_min2:FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_TRACE_ROW_SPAN_COMPONENT_FILTER=1,FASTEDGE_DIRECT_TRACE_ROW_SPAN_MIN_DARK_PIXELS=2' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v216-active-scope-filter-sweep --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v216_verify_control:' --case 'v216_verify_scope_filter_min2:FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_TRACE_ROW_SPAN_COMPONENT_FILTER=1,FASTEDGE_DIRECT_TRACE_ROW_SPAN_MIN_DARK_PIXELS=2' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v216-active-scope-filter-min2-verify --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v216-active-scope-filter-sweep/20260708T113133Z_e6f8e2257853_8d2d5feb068a_db59cb5423fe/`
  - `metrics/cm5-fastedge-runs-v216-active-scope-filter-min2-verify/20260708T113154Z_e6f8e2257853_8d2d5feb068a_db59cb5423fe/`
- Result:
  - All tested cases preserved 1366 detections.
  - One-repeat `scope_filter_min2` looked slightly promising: wall p95 1.875220 ms versus control 1.922035 ms.
  - Three-repeat verification failed:
    - Control mean wall p95: 1.889201 ms; mean `emit_trace_cc_runs` p95: 1.043446 ms.
    - `scope_filter_min2` mean wall p95: 2.273767 ms; mean `emit_trace_cc_runs` p95: 1.396527 ms.
- Decision:
  - Reject. The existing active-scope component filter is too expensive/noisy for this detector shape and can blow up emit/publish.

## V215 - active-scope cell source retune

- Status: rejected env retest; no code changed.
- Shape:
  - Retested existing coarse active-cell source under current V207 baseline:
    - `FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1`
    - plus `FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS_PAD=1`
    - plus `FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS_PAD=2`
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v215_control:' --case 'v215_active_scope:FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1' --case 'v215_active_scope_pad1:FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS_PAD=1' --case 'v215_active_scope_pad2:FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS_PAD=2' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v215-active-scope-retune --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v215-active-scope-retune/20260708T113037Z_e6f8e2257853_8d2d5feb068a_db59cb5423fe/`
- Result:
  - All cases preserved 1366 detections.
  - Control mean wall p95: 1.978739 ms; mean `emit_trace_cc_runs` p95: 1.064440 ms.
  - Active-scope pad0 mean wall p95: 1.946312 ms, but mean `emit_trace_cc_runs` p95 worsened to 1.073615 ms.
  - Active-scope pad1/pad2 were worse: mean wall p95 2.048858 ms and 2.099646 ms.
- Decision:
  - Reject. The current active-scope source does not remove enough hot exact emit work to pay for itself.

## V214 - bitset span16 zero-row precheck

- Status: rejected code probe; code reverted.
- Shape:
  - Added opt-in `FASTEDGE_V214_BITSET_SPAN16_ZERO_PRECHECK=1`.
  - Applied the V207-style scalar empty-row precheck to the bitset slab emitter's single span16 branch before the exact bitmask read.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v214_control:' --case 'v214_bitset_span16_zero_precheck:FASTEDGE_V214_BITSET_SPAN16_ZERO_PRECHECK=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v214-bitset-span16-zero-precheck --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v214-bitset-span16-zero-precheck/20260708T103239Z_e6f8e2257853_e92b42fbb03d_b86733e9ab9b/`
- Result:
  - Both cases preserved 1366 detections.
  - Control `detect_wall` p95 mean: 2.054351 ms; V214 p95 mean: 2.007658 ms.
  - Control `emit_trace_cc_runs` p95 mean: 1.099485 ms; V214 p95 mean: 1.117620 ms.
- Decision:
  - Reject. The apparent wall change came from non-emit noise; the target emit stage regressed.

## V213 - hybrid8 baked default candidate

- Status: rejected default candidate; default reverted to hybrid64.
- Shape:
  - Temporarily changed `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` default in `tools/fastedge-env` from `64` to `8`.
  - Compared baked hybrid8 against explicit hybrid64.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v213_baked_hybrid8:' --case 'v213_explicit_hybrid64:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=64' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v213-hybrid8-baked --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v213-hybrid8-baked/20260708T103056Z_e6f8e2257853_ce5811239afb_2075e3101002/`
- Result:
  - Both cases preserved 1366 detections.
  - Baked hybrid8 `detect_wall` p95 mean: 1.935636 ms; explicit hybrid64 p95 mean: 1.930101 ms.
  - Baked hybrid8 `emit_trace_cc_runs` p95 mean: 1.071718 ms; explicit hybrid64 p95 mean: 1.005339 ms.
- Decision:
  - Reject. Hybrid8 did not survive baked-default proof and was worse in the target emit stage.

## V212 - backend routing sweep

- Status: rejected env sweep; no code changed.
- Shape:
  - Tested current hybrid64 against bitset-all, vector-all, hybrid16, hybrid32, and hybrid128.
  - Verified hybrid8, hybrid16, and hybrid24 after hybrid16 looked interesting in the first sweep.
- CM5 commands:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v212_control:' --case 'v212_bitset_all:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --case 'v212_vector_all:FASTEDGE_DIRECT_SLAB_BITSET_ROWS=0' --case 'v212_hybrid16:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=16' --case 'v212_hybrid32:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32' --case 'v212_hybrid128:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=128' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v212-backend-routing-sweep --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v212_verify_control:' --case 'v212_verify_hybrid8:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=8' --case 'v212_verify_hybrid16:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=16' --case 'v212_verify_hybrid24:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=24' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v212-backend-routing-verify --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v212-backend-routing-sweep/20260708T102916Z_e6f8e2257853_8d2d5feb068a_db59cb5423fe/`
  - `metrics/cm5-fastedge-runs-v212-backend-routing-verify/20260708T102933Z_e6f8e2257853_8d2d5feb068a_db59cb5423fe/`
- Result:
  - All tested routing cases preserved 1366 detections.
  - Extremes lost in the one-repeat sweep: bitset-all p95 1.959266 ms, vector-all p95 2.118897 ms, control p95 1.796586 ms.
  - Three-repeat verify showed hybrid8 mean wall p95 1.847754 ms and mean emit p95 0.994306 ms versus control mean wall p95 2.040756 ms and mean emit p95 1.201805 ms, but this was noise-sensitive and required baked proof.
- Decision:
  - Do not promote from the env sweep alone. V213 baked proof was required and rejected hybrid8.

## V211 - NEON span16 zero-row precheck

- Status: rejected code probe; code reverted.
- Shape:
  - Added opt-in `FASTEDGE_V211_NEON_SPAN16_ZERO_PRECHECK=1`.
  - Replaced the V207 scalar 16-byte empty-row test with a NEON load/compare/reduce test when enabled.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v211_control:' --case 'v211_neon_span16_precheck:FASTEDGE_V211_NEON_SPAN16_ZERO_PRECHECK=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v211-neon-span16-precheck --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v211-neon-span16-precheck/20260708T102706Z_e6f8e2257853_df8c563e5e3a_493dcc622be0/`
- Result:
  - Both cases preserved 1366 detections.
  - Control `detect_wall` p95 mean: 1.969100 ms; V211 p95 mean: 2.111131 ms.
  - Control `emit_trace_cc_runs` p95 mean: 1.067464 ms; V211 p95 mean: 1.144318 ms.
- Decision:
  - Reject. The NEON reduction did not beat the scalar short-circuit shape on CM5.

## V210 - row-emitter env sweep

- Status: rejected env sweep; no code changed.
- Shape:
  - Swept existing row-emitter knobs after V209 rejected:
    - `FASTEDGE_DIRECT_SLAB_BULK_DRAIN_ROWS=0`
    - `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4`
    - `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=0`
    - `FASTEDGE_DIRECT_ROW_GROUP_SAME_CUTOFF=0`
    - `FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1`
    - `FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1,FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1`
    - `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=16`
    - `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32`
  - Verified `unroll_same`, `cap32`, and their combo over three repeats.
- CM5 artifacts:
  - `metrics/cm5-fastedge-runs-v210-row-emit-sweep/20260708T102401Z_e6f8e2257853_8d2d5feb068a_db59cb5423fe/`
  - `metrics/cm5-fastedge-runs-v210-row-emit-verify/20260708T102435Z_e6f8e2257853_8d2d5feb068a_db59cb5423fe/`
- Result:
  - All cases preserved 1366 detections.
  - One-repeat `unroll_same` and `cap32` looked promising, but three-repeat verification failed to beat control:
    - Control mean wall p95: 1.937582 ms; mean emit p95: 1.054018 ms.
    - `unroll_same` mean wall p95: 1.946538 ms; mean emit p95: 1.055747 ms.
    - `cap32` mean wall p95: 2.034525 ms; mean emit p95: 1.120897 ms.
    - Combo mean wall p95: 1.982315 ms; mean emit p95: 1.107838 ms.
- Decision:
  - Reject. The apparent wins were one-repeat noise and existing defaults remain better.

## V209 - scalar exact span16 mask

- Status: rejected code probe; code reverted.
- Shape:
  - Added opt-in `FASTEDGE_V209_SPAN16_SCALAR_MASK=1`.
  - Replaced V207's scalar empty-row precheck plus NEON exact mask on nonzero rows with one scalar exact mask pass for the span16 branch.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v209_control:' --case 'v209_span16_scalar_mask:FASTEDGE_V209_SPAN16_SCALAR_MASK=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v209-span16-scalar-mask --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v209-span16-scalar-mask/20260708T102127Z_e6f8e2257853_354053280a31_46dd0fedfe3e/`
- Result:
  - Both cases preserved 1366 detections.
  - Control `detect_wall` p95 mean: 1.841230 ms; V209 p95 mean: 1.969392 ms.
  - Control `emit_trace_cc_runs` p95 mean: 0.997354 ms; V209 p95 mean: 1.063390 ms.
- Decision:
  - Reject. Avoiding the second pass on nonzero rows was not worth losing the existing NEON exact-mask path.

## V208 - current emit attribution

- Status: diagnostic complete; no detector behavior change.
- Shape:
  - Ran V207 with low-overhead row-stage/emit counters:
    - `FASTEDGE_DIRECT_PROFILE=1`
    - `FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1`
    - `FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1`
  - Ran a second intrusive detail-timer pass with `FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1` to split the hot slab-fill loop. The detail-timer wall numbers are not representative because the timers themselves add substantial overhead.
- CM5 commands:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v208_emit_attribution:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v208-emit-attribution --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v208_emit_detail_timers:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v208-emit-detail-timers --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v208-emit-attribution/20260708T101345Z_e6f8e2257853_13d3db02264e_96c02d800e76/`
  - `metrics/cm5-fastedge-runs-v208-emit-detail-timers/20260708T101500Z_e6f8e2257853_13d3db02264e_96c02d800e76/`
- Result:
  - Both diagnostic runs preserved 1366 detections.
  - Low-overhead production attribution p95:
    - `emit_trace_cc_runs`: 1.083453 ms.
    - `trace_publish`: 0.723505 ms.
    - `trace_publish_row_emit`: 0.493552 ms.
    - `trace_publish_row_label`: 0.097859 ms.
    - `trace_publish_select`: 0.050535 ms.
    - `trace_publish_unaccounted`: 0.066800 ms.
    - `trace_slab_cell_fill`: 0.431731 ms.
    - `trace_slab_scan`: 0.046201 ms.
    - `trace_slab_clear`: 0.003688 ms.
  - Production ratios:
    - `trace_publish` is about 67% of `emit_trace_cc_runs` p95.
    - `trace_publish_row_emit` is about 68% of `trace_publish` p95.
    - `trace_slab_cell_fill` is about 87% of `trace_publish_row_emit` p95.
  - Work counters at p95:
    - `trace_emit_active_cells`: 2070.450.
    - `trace_emit_partial_cells`: 1951.050.
    - `trace_emit_single_bitmask16_rows`: 15088.800.
    - `trace_emit_grouped_mask_rows`: 7488.800.
    - `trace_emit_raw_zero_masks`: 6170.150.
    - `trace_emit_raw_mixed_masks`: 12488.850.
    - `trace_emit_row_runs`: 9615.150.
  - Intrusive detail-timer split of `trace_slab_cell_fill` p95:
    - `trace_slab_bit_read`: 0.411988 ms.
    - `trace_slab_run_push`: 0.457273 ms.
    - `trace_slab_profile`: 0.508647 ms.
    - `trace_slab_cell_fill_unaccounted`: 1.870230 ms.
    - This confirms bit reads and run pushes both matter, but the largest measured bucket is loop/control/profile overhead. Because timers inflate the run, use this only for attribution, not as a speed baseline.
- Code map:
  - `emit_trace_cc_runs` is measured around `emit_fastedge_mask_cc_runs_from_cached_grids_for_mode_scoped` in `crates/aruco/src/live_detector_impl.rs`.
  - `trace_publish` is the two-range rowrun publisher in `crates/aruco/src/labeled_rowrun_bands.rs`.
  - `trace_publish_row_emit` is the wall max of top/bottom row emit in `crates/mask/src/labeled_rowrun_range.rs`.
  - The hot inner loop is `emit_threshold_active_cell_slab_run_entries` in `crates/mask/src/row_threshold_runs.rs`, especially the active-cell loop, grouped/single span16 row reads, and run-push calls.
- Decision:
  - The next optimization should target `trace_slab_cell_fill`, not slab clear, slab scan, select, or row label.
  - Best candidates:
    - Upstream per-active-cell row mask/row-min sidecar to remove zero-row visits before entering the hot loop.
    - Fuse V207 zero precheck and bitmask generation for span16 rows to avoid double work on nonzero rows.
    - Reduce generic grouped/same-cutoff control overhead without routing more work through slower grouped run expansion.

## V207 - span16 zero-row precheck

- Status: promoted emit baseline; code kept default-on with explicit env off switch.
- Shape:
  - Added `FASTEDGE_V207_SPAN16_ZERO_PRECHECK`, defaulting to on.
  - Added a narrow scalar 16-byte threshold precheck inside the hot single-partial span16 branch of `emit_threshold_active_cell_slab_run_entries`.
  - If no pixel in that row span is <= cutoff, the path records the same zero-row profile observation when profiling is enabled and skips the heavier bitmask read/run emission.
  - No downstream geometry, run merge, CC label, ROI, or decode behavior is intentionally changed.
- Why testing:
  - V203 showed p95 zero mask volume was large enough to matter: `trace_emit_raw_zero_masks` around 6170 p95 and `trace_emit_single16_zero_masks` around 5484 p95.
  - V204/V206 showed larger structural rewrites moved work shape but did not reliably improve wall p95. V207 instead attacks dead row work at the smallest branch with exact semantics.
- CM5 commands:
  - Opt-in proof:
    - `scripts/cm5-one-pass-detector-test.sh --case 'v207_control:' --case 'v207_span16_zero_precheck:FASTEDGE_V207_SPAN16_ZERO_PRECHECK=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v207-span16-zero-precheck --allow-fail`
  - No-build verification:
    - `scripts/cm5-one-pass-detector-test.sh --case 'v207_verify_control:' --case 'v207_verify_span16_zero_precheck:FASTEDGE_V207_SPAN16_ZERO_PRECHECK=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v207-span16-zero-precheck-verify --allow-fail`
  - Baked default proof:
    - `scripts/cm5-one-pass-detector-test.sh --case 'v207_baked_default:' --case 'v207_baked_off:FASTEDGE_V207_SPAN16_ZERO_PRECHECK=0' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v207-span16-zero-precheck-baked --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v207-span16-zero-precheck/20260708T091852Z_e6f8e2257853_f8c7781ff23d_f976ba581086/`
  - `metrics/cm5-fastedge-runs-v207-span16-zero-precheck-verify/20260708T091929Z_e6f8e2257853_f8c7781ff23d_f976ba581086/`
  - `metrics/cm5-fastedge-runs-v207-span16-zero-precheck-baked/20260708T092126Z_e6f8e2257853_13d3db02264e_96c02d800e76/`
- Result:
  - All runs preserved 1366 detections.
  - Opt-in proof:
    - Control `detect_wall` p95 mean: 2.059806 ms.
    - V207 opt-in `detect_wall` p95 mean: 1.984805 ms.
    - Control `emit_trace_cc_runs` p95 mean: 1.141615 ms.
    - V207 opt-in `emit_trace_cc_runs` p95 mean: 1.066025 ms.
  - No-build verification:
    - Control `detect_wall` p95 mean: 2.391184 ms.
    - V207 opt-in `detect_wall` p95 mean: 2.043983 ms.
    - Control `emit_trace_cc_runs` p95 mean: 1.264402 ms.
    - V207 opt-in `emit_trace_cc_runs` p95 mean: 1.063661 ms.
  - Baked default proof:
    - Default-on `detect_wall` p95s: 2.285497 / 1.876145 / 1.850429 ms, mean 2.004024 ms.
    - Explicit-off `detect_wall` p95s: 2.134367 / 2.352436 / 3.535272 ms, mean 2.674025 ms.
    - Default-on `emit_trace_cc_runs` p95s: 1.060658 / 1.021281 / 1.045977 ms, mean 1.042639 ms.
    - Explicit-off `emit_trace_cc_runs` p95s: 1.018589 / 1.506760 / 2.985876 ms, mean 1.837075 ms.
- Decision:
  - Promote V207 as the current emit baseline because it preserved detections and repeatedly reduced the target emit/publish tail in opt-in, verify, and baked-default checks.
  - It is not the final detector goal: baked default wall p95 is still about 2.0 ms mean, so V208 must continue attacking remaining emit/publish work.
  - Next likely strike: a true upstream row-min/row-active sidecar so zero-row skips do not require even the scalar precheck. That needs careful half-step grid plumbing, not a second downstream representation.

## V206 - row-local vector-slab scratch

- Status: rejected code probe; code reverted.
- Shape:
  - Added an opt-in no-support row-vector slab emitter in `crates/mask/src/row_threshold_runs.rs` behind `FASTEDGE_V206_ROWLOCAL_VEC_SLAB=1`.
  - The probe stored per-row temporary runs as row-local `ComponentRowRunEntry` values, then converted to final component run entries during drain.
  - Intended mechanism: remove `y` from the hot temporary run payload and reduce row-vector slab write traffic.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v206_control:' --case 'v206_rowlocal_vec_slab:FASTEDGE_V206_ROWLOCAL_VEC_SLAB=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v206-rowlocal-vec-slab --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v206-rowlocal-vec-slab/20260708T090924Z_e6f8e2257853_b8d5ce9e717c_a42c9f8d8deb/`
- Result:
  - Both control and candidate preserved 1366 detections.
  - Detection-set comparison was exact: zero missing and zero extra rows for every control/candidate repeat.
  - Control wall p95s: 1.935448 / 2.016916 / 2.109888 ms, mean 2.020751 ms.
  - V206 wall p95s: 2.305345 / 2.095668 / 1.875473 ms, mean 2.092162 ms.
  - Control `emit_trace_cc_runs` p95 mean: 1.053315 ms.
  - V206 `emit_trace_cc_runs` p95 mean: 1.255985 ms.
  - Control `trace_publish` p95 mean: 0.704579 ms.
  - V206 `trace_publish` p95 mean: 0.819709 ms.
- Decision:
  - Reject and revert. The output was exactly safe, but the conversion/drain shape made the target stage worse.
  - Lesson for V207: do not add a second row-temp representation unless it removes substantially more work than it adds. The next emit strike should skip provably empty per-cell rows before bitmask/run emission, preferably via an upstream row-min sidecar rather than a second drain format.

## V205 - inline hot helper probe

- Status: rejected/invalid code probe; code reverted.
- Shape:
  - Temporarily added `#[inline(always)]` to hot run-entry helpers and profile helper functions in `crates/mask/src/row_threshold_runs.rs`.
  - Intended to test whether no-op helper/profiling call overhead in the row-vector slab emitter contributed materially to `emit_trace_cc_runs`.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v205_inline_control:' --case 'v205_inline_hot_helpers:FASTEDGE_V205_INLINE_HOT_HELPERS=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v205-inline-hot-helpers --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v205-inline-hot-helpers/20260708T090135Z_e6f8e2257853_9f6ab0861a05_5bc309f99631/`
- Result:
  - All cases preserved 1366 detections.
  - This was not a valid A/B because the `FASTEDGE_V205_INLINE_HOT_HELPERS` env flag did not control the compile-time inline attributes; control and candidate used the same binary code shape.
  - Observed wall p95s therefore measure only repeat noise:
    - Control labels: 1.830262 / 1.745952 / 1.840685 ms.
    - Candidate labels: 1.892675 / 1.789227 / 1.773651 ms.
- Decision:
  - Reject and revert. Do not use these numbers as evidence for inlining.
  - V206 should be a real behavior-preserving structural emit probe with a runtime gate or a baked/off proof that actually compares different code paths.

## V204 - mixed16 row-vector grouping

- Status: rejected code probe; code reverted.
- Shape:
  - Added opt-in row-vector slab grouping in `crates/mask/src/row_threshold_runs.rs`:
    - `FASTEDGE_V204_MIXED16_VEC_GROUP=1`
    - `FASTEDGE_V204_MIXED16_VEC_GROUP_MIN`
  - The path grouped adjacent 16-wide partial active cells with mixed cutoffs into one packed `u64` row mask before calling the existing grouped run emitter.
  - It was guarded off when `FASTEDGE_DIRECT_FILL_RUN_GAPS` was enabled so grouped gap fill could not change semantics across 16-wide cell boundaries.
- Why testing:
  - V203 showed high p95 volume in `trace_emit_single_bitmask16_rows` and mixed masks.
  - The intended mechanism was to reduce single16 dispatch/run-push overhead without changing emitted runs or downstream detector stages.
- CM5 commands:
  - Profile/mechanism:
    - `scripts/cm5-one-pass-detector-test.sh --case 'v204_profile_control:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --case 'v204_profile_mixed16_vec_group:FASTEDGE_V204_MIXED16_VEC_GROUP=1,FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v204-mixed16-vec-group-profile --allow-fail`
  - Initial proof:
    - `scripts/cm5-one-pass-detector-test.sh --case 'v204_control:' --case 'v204_mixed16_vec_group:FASTEDGE_V204_MIXED16_VEC_GROUP=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v204-mixed16-vec-group --allow-fail`
  - Min-count sweep:
    - `scripts/cm5-one-pass-detector-test.sh --case 'v204_tune_control:' --case 'v204_min2:FASTEDGE_V204_MIXED16_VEC_GROUP=1,FASTEDGE_V204_MIXED16_VEC_GROUP_MIN=2' --case 'v204_min3:FASTEDGE_V204_MIXED16_VEC_GROUP=1,FASTEDGE_V204_MIXED16_VEC_GROUP_MIN=3' --case 'v204_min4:FASTEDGE_V204_MIXED16_VEC_GROUP=1,FASTEDGE_V204_MIXED16_VEC_GROUP_MIN=4' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v204-mixed16-vec-group-tune --allow-fail`
  - Min4 proof:
    - `scripts/cm5-one-pass-detector-test.sh --case 'v204_min4_control:' --case 'v204_min4:FASTEDGE_V204_MIXED16_VEC_GROUP=1,FASTEDGE_V204_MIXED16_VEC_GROUP_MIN=4' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v204-mixed16-min4-proof --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v204-mixed16-vec-group-profile/20260708T083612Z_e6f8e2257853_5d58a6ee06c6_f06daa137617/`
  - `metrics/cm5-fastedge-runs-v204-mixed16-vec-group/20260708T083714Z_e6f8e2257853_5d58a6ee06c6_f06daa137617/`
  - `metrics/cm5-fastedge-runs-v204-mixed16-vec-group-tune/20260708T083911Z_e6f8e2257853_3cb6797fbee4_eac6d1045c5b/`
  - `metrics/cm5-fastedge-runs-v204-mixed16-min4-proof/20260708T083925Z_e6f8e2257853_3cb6797fbee4_eac6d1045c5b/`
- Result:
  - All V204 runs preserved 1366 detections.
  - Min4 proof had exact detection sets versus control: zero missing/extra rows in all repeats.
  - Profile mechanism did move work shape:
    - `trace_emit_single_bitmask16_rows` p95: 15728 -> 5456.
    - `trace_emit_grouped_mask_rows` p95: 7584 -> 10352.
    - `trace_emit_row_runs` and `mask_pixels` stayed unchanged.
  - Initial unrestricted grouping proof did not beat control:
    - Control `detect_wall` p95s: 1.987598 / 1.799991 / 2.108342 ms.
    - Mixed16 `detect_wall` p95s: 1.954054 / 1.939013 / 2.107669 ms.
  - Min-count one-repeat sweep looked best at min4:
    - Control `detect_wall` p95: 1.858885 ms.
    - Min2: 1.830330 ms.
    - Min3: 1.825286 ms.
    - Min4: 1.804175 ms.
  - Min4 three-repeat proof failed:
    - Control `detect_wall` p95s: 1.812675 / 2.050354 / 2.115307 ms, mean 1.992779 ms.
    - Min4 `detect_wall` p95s: 1.856567 / 2.216293 / 1.967194 ms, mean 2.013351 ms.
    - Control `emit_trace_cc_runs` p95 mean: 1.043146 ms.
    - Min4 `emit_trace_cc_runs` p95 mean: 1.088589 ms.
    - Min4 did improve `decode_post` p95 mean from 0.308698 ms to 0.294388 ms, but not enough to offset the emit regression.
- Decision:
  - Reject and revert. The work-shape shift was real and accuracy-safe, but the grouped path traded specialized span-16 emission for generic grouped emission and did not improve the actual three-repeat CM5 wall/emit requirement.
  - Lesson for V205: do not chase grouping purely by counter movement. A candidate must reduce `emit_trace_cc_runs` p95 directly, or remove emitted work before the row-vector slab path without changing final detection geometry.

## V203 - current mixed-cell feature refresh

- Status: diagnostic complete; no behavior change.
- Shape:
  - Refresh current row-stage profile and 8x8 cell feature capture after V200-V202:
    - `FASTEDGE_DIRECT_PROFILE=1`
    - `FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1`
    - `FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1`
    - `--cell-features`
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v203_mixed_cell_features:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --cell-features --out metrics/cm5-fastedge-runs-v203-mixed-cell-features --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v203-mixed-cell-features/20260708T082657Z_e6f8e2257853_ed29407b47a7_e4a37e139727/`
- Result:
  - Preserved 1366 detections.
  - Profiled p95:
    - `detect_wall`: 1.993965 ms.
    - `emit_trace_cc_runs`: 1.084964 ms.
    - `trace_publish`: 0.715081 ms.
    - `trace_publish_select`: 0.050436 ms.
    - `trace_publish_row_emit`: 0.443825 ms.
    - `trace_publish_row_label`: 0.096493 ms.
    - `trace_slab_cell_fill`: 0.400573 ms.
    - `trace_slab_scan`: 0.041571 ms.
    - `decode_post`: 0.290588 ms.
  - Work-shape p95:
    - `trace_emit_active_cells`: 2070.450.
    - `trace_emit_partial_cells`: 1951.050.
    - `trace_emit_slab_vec_active_cells`: 1938.600.
    - `trace_emit_slab_vec_row_runs`: 9292.200.
    - `trace_emit_single_bitmask16_rows`: 15088.800.
    - `trace_emit_grouped_mask_rows`: 7488.800.
    - `trace_emit_raw_mixed_masks`: 12488.850.
    - `trace_emit_popcnt_le4_masks`: 3007.550.
    - `trace_emit_row_runs`: 9615.150.
- Cell feature observations:
  - `cell_features_8x8.csv` contains 744000 cells.
  - Touched cells: 267527 total, 165650 detection-related, 101877 outside final detection geometry.
  - Touched run pixels: 11734338 total, 7674223 detection-related, 4060115 outside final detection geometry.
  - Touched row-run contribution: 1779960 total, 1129327 detection-related, 650633 outside final detection geometry.
  - Simple low-range predicates are not safe enough by themselves:
    - `range < 14`: 102102 touched cells, 41385 outside final detection geometry, 60717 detection-related.
    - `range < 14 && neighbor_range14 == 0`: 23026 touched cells, 12685 outside final detection geometry, 10341 detection-related.
    - `range < 16 && neighbor_range16 == 0`: 28386 touched cells, 15990 outside final detection geometry, 12396 detection-related.
  - Worst dead-work-heavy frames by touched cells remain `j3`, `cap001`, `cap002`, `j5`, `j2`, and related cap/j frames.
- Decision:
  - Diagnostic only. The data confirms there is substantial dead touched-cell work, but the cheap range/support predicates still intersect many final detections.
  - Do not pursue a blunt mixed-cell range/support pruning rule as V204. The next useful code probe needs either a more detection-preserving upstream signal or a structural reduction inside row emit for mixed/sparse masks.

## V202 - tunable partial-heavy bitset reroute

- Status: rejected code probe; code reverted.
- Shape:
  - Reintroduced an opt-in tunable partial-heavy bitset reroute in `crates/mask/src/row_threshold_runs.rs`:
    - `FASTEDGE_V202_PARTIAL_HEAVY_BITSET=1`
    - `FASTEDGE_V202_PARTIAL_HEAVY_MIN`
    - `FASTEDGE_V202_PARTIAL_HEAVY_RATIO_NUM`
    - `FASTEDGE_V202_PARTIAL_HEAVY_RATIO_DEN`
    - `FASTEDGE_V202_PARTIAL_HEAVY_ZERO_FULL_MIN`
  - Only changed routing inside the existing no-support slab-bitset hybrid branch. Bands that would otherwise use vector slab could be sent to the existing bitset emitter when the active-cell band was partial-heavy.
- Why testing:
  - V196 proved this direction can move row-stage work from vector slab to bitset and reduce `emit_trace_cc_runs` in one artifact.
  - V197 rejected broad/default partial-heavy and showed zero32-only was too small but slightly promising; V202 retested the stricter shapes against the current baseline after V200/V201.
- CM5 sweep command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v202_sweep_control:' --case 'v202_min64:FASTEDGE_V202_PARTIAL_HEAVY_BITSET=1,FASTEDGE_V202_PARTIAL_HEAVY_MIN=64,FASTEDGE_V202_PARTIAL_HEAVY_ZERO_FULL_MIN=64' --case 'v202_min48:FASTEDGE_V202_PARTIAL_HEAVY_BITSET=1,FASTEDGE_V202_PARTIAL_HEAVY_MIN=48,FASTEDGE_V202_PARTIAL_HEAVY_ZERO_FULL_MIN=48' --case 'v202_zero32_only:FASTEDGE_V202_PARTIAL_HEAVY_BITSET=1,FASTEDGE_V202_PARTIAL_HEAVY_MIN=9999,FASTEDGE_V202_PARTIAL_HEAVY_ZERO_FULL_MIN=32' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v202-partial-heavy-sweep --allow-fail`
- Sweep artifact:
  - `metrics/cm5-fastedge-runs-v202-partial-heavy-sweep/20260708T082329Z_e6f8e2257853_7c4a0cea2c2b_a8376ef27819/`
- Sweep result:
  - All cases preserved 1366 detections.
  - One-repeat wall p95:
    - Control: 1.864531 ms.
    - Min64: 2.289662 ms.
    - Min48: 2.017564 ms.
    - Zero32-only: 1.786762 ms.
- CM5 proof command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v202_proof_control:' --case 'v202_zero32_only:FASTEDGE_V202_PARTIAL_HEAVY_BITSET=1,FASTEDGE_V202_PARTIAL_HEAVY_MIN=9999,FASTEDGE_V202_PARTIAL_HEAVY_ZERO_FULL_MIN=32' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v202-zero32-proof --allow-fail`
- Proof artifact:
  - `metrics/cm5-fastedge-runs-v202-zero32-proof/20260708T082349Z_e6f8e2257853_7c4a0cea2c2b_a8376ef27819/`
- Proof result:
  - Both cases preserved 1366 detections and exact detection sets (`detection_mismatch_count=0`).
  - Mean p95 over three repeats:
    - `detect_wall`: control 2.124977 ms, zero32-only 2.115344 ms.
    - `internal_total`: control 2.058709 ms, zero32-only 2.084420 ms.
    - `emit_trace_cc_runs`: control 1.185012 ms, zero32-only 1.150217 ms.
    - `trace_publish`: control 0.802319 ms, zero32-only 0.800404 ms.
    - `decode_post`: control 0.292579 ms, zero32-only 0.288663 ms.
- Decision:
  - Reject. Zero32-only again nudged `emit_trace_cc_runs` but did not produce a meaningful wall p95 win and worsened internal p95.
  - Min48/min64 regressed badly in the selector run. Partial-heavy rerouting is not the standalone path to the sub-1.5ms target.

## V201 - long same-cutoff row-vector slab grouping

- Status: rejected code probe; code reverted.
- Shape:
  - Added opt-in `FASTEDGE_V201_LONG_SAME_CUTOFF_GROUP=1` in `crates/mask/src/row_threshold_runs.rs`.
  - In `emit_threshold_active_cell_slab_run_entries`, contiguous 16-wide partial active cells with the same cutoff were detected past the existing 4-cell cap, then emitted in existing <=4-cell read chunks while carrying the same per-row pending run state.
- Why testing:
  - V172/V173/V200 show the regular-path p95 tail is dominated by row-vector slab partial-cell work and emitted row-run volume.
  - The intent was to reduce repeated same-cutoff dispatch/control without changing active-cell selection, emitted run semantics, publish, or decode.
- CM5 proof command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v201_control:' --case 'v201_long_same_cutoff:FASTEDGE_V201_LONG_SAME_CUTOFF_GROUP=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v201-long-same-cutoff --allow-fail`
- CM5 proof artifact:
  - `metrics/cm5-fastedge-runs-v201-long-same-cutoff/20260708T081730Z_e6f8e2257853_81b550f5f338_3bfc696aaaf1/`
- Result:
  - All runs preserved 1366 detections and exact detection sets (`detection_mismatch_count=0`).
  - Mean p95 over three repeats:
    - `detect_wall`: control 1.898490 ms, long-same-cutoff 1.926807 ms.
    - `internal_total`: control 1.882321 ms, long-same-cutoff 1.903004 ms.
    - `emit_trace_cc_runs`: control 1.023290 ms, long-same-cutoff 1.025568 ms.
    - `trace_publish`: control 0.693130 ms, long-same-cutoff 0.685417 ms.
    - `decode_post`: control 0.302402 ms, long-same-cutoff 0.302871 ms.
- Mechanism profile command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v201_profile_control:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1' --case 'v201_profile_long_same_cutoff:FASTEDGE_V201_LONG_SAME_CUTOFF_GROUP=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v201-long-same-cutoff-profile --allow-fail`
- Mechanism profile artifact:
  - `metrics/cm5-fastedge-runs-v201-long-same-cutoff-profile/20260708T081809Z_e6f8e2257853_81b550f5f338_3bfc696aaaf1/`
- Mechanism result:
  - Work shape barely moved:
    - `trace_emit_dispatch_pair_same` p95: 468.050 -> 460.750.
    - `trace_emit_dispatch_single_partial` p95: 943.050 -> 942.200.
    - `trace_emit_row_runs` p95 unchanged at 9615.150.
    - `trace_publish_row_emit` p95 tied: 0.445707 -> 0.445641 ms.
    - `trace_slab_cell_fill` p95 tied: 0.399160 -> 0.400554 ms.
- Decision:
  - Reject. The probe preserved outputs but did not materially reduce the intended row-vector slab work shape or the actual wall p95.
  - Same-cutoff groups longer than four cells are not common enough in the current active-cell stream to be a useful standalone lever.

## V200 - current row-tail counter refresh

- Status: diagnostic complete; no behavior change.
- Shape:
  - Refreshed current regular-path row-stage counters after V199 using existing instrumentation:
    - `FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1`
    - `FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1`
    - `FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1`
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v200_row_tail_counters:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v200-row-tail-counters --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v200-row-tail-counters/20260708T081212Z_e6f8e2257853_ed29407b47a7_e4a37e139727/`
- Result:
  - Preserved 1366 detections.
  - Profiled p95:
    - `detect_wall`: 2.259816 ms.
    - `internal_total`: 2.227509 ms.
    - `emit_trace_cc_runs`: 1.261288 ms.
    - `trace_publish`: 0.785717 ms.
    - `trace_publish_row_emit`: 0.442638 ms.
    - `trace_publish_row_label`: 0.097953 ms.
    - `trace_slab_cell_fill`: 0.399615 ms.
    - `trace_slab_scan`: 0.039237 ms.
    - `decode_post`: 0.305245 ms.
  - Work-shape p95:
    - `trace_emit_active_cells`: 2070.450.
    - `trace_emit_slab_vec_active_cells`: 1938.600.
    - `trace_emit_slab_vec_row_runs`: 9292.200.
    - `trace_emit_row_runs`: 9615.150.
    - `trace_emit_single_bitmask16_rows`: 15088.800.
    - `trace_emit_grouped_mask_rows`: 7488.800.
    - `trace_emit_raw_mixed_masks`: 12488.850.
    - `trace_label_previous_scan_count`: 9217.950.
- Decision:
  - Diagnostic only. It confirms the actionable row-stage tail is still row-vector slab cell fill / mixed 16-bit row expansion / emitted row-run volume.
  - `trace_publish_row_label` remains too small to be the main lever, and publish scheduling tails are real but not cleanly actionable given prior V192/V93/V94 rejections.

## V199 - guarded-corner no-candidate early-out

- Status: rejected code probe; code reverted.
- Shape:
  - Tested an opt-in `FASTEDGE_V199_GUARDED_CORNER_EARLY_OUT=1` path in `crates/aruco/src/final_geometry_refine.rs`.
  - When guarded corner refine had `target_border_below <= 0`, it selected non-gray-dependent hard candidates before acquiring luma rows and returned early if no candidates existed.
- Why testing:
  - Current `final_corner_postprocess` still pays setup cost even when guarded corner targeting selects no detections. This looked like a cheap way to reduce late-stage p95 without touching decode semantics or detection quality.
- CM5 proof command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v199_control:' --case 'v199_guarded_corner_early_out:FASTEDGE_V199_GUARDED_CORNER_EARLY_OUT=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v199-guarded-corner-early-out --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v199-guarded-corner-early-out/20260708T080817Z_e6f8e2257853_5eefebe03f20_15f229155fc1/`
- Result:
  - All cases preserved 1366 detections and exact detection sets (`detection_mismatch_count=0`).
  - Mean p95 over three repeats:
    - `detect_wall`: control 1.949312 ms, early-out 1.804204 ms.
    - `internal_total`: control 1.928042 ms, early-out 1.783709 ms.
    - `emit_trace_cc_runs`: control 1.061110 ms, early-out 0.933975 ms.
    - `trace_publish`: control 0.710422 ms, early-out 0.618445 ms.
    - `decode_post`: control 0.285985 ms, early-out 0.290916 ms.
    - `final_postprocess`: control 0.088773 ms, early-out 0.090585 ms.
    - `final_corner_postprocess`: control 0.057263 ms, early-out 0.062889 ms.
- Decision:
  - Reject. Although wall p95 was lower in this paired run, the targeted corner/postprocess stage was neutral-to-worse and the apparent win came from unrelated row-stage emit/publish variation.
  - No behavior change kept.

## V198 - current failed-local split-kind ablation

- Status: rejected env selector; no code changed.
- Shape:
  - Retest failed-local split-kind ablations against the current baseline because current defaults and earlier decode work differ from old V105/V45-era data.
  - Cases disable one split family at a time:
    - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_PARALLELOGRAM=0`
    - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SIDE=0`
    - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_BASE_TRANSLATE=0`
    - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SCALED_TRANSLATE=0`
- Why testing:
  - Current failed-local split work still generates about 74 candidates avg / 218 p95, rejects nearly all of them, and accepts under 1 avg / 5 p95.
  - Each family had nonzero accepts in current work stats, but one might still have been redundant for final detections.
- CM5 selector command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v198_splitkind_control:' --case 'v198_no_parallelogram:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_PARALLELOGRAM=0' --case 'v198_no_side:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SIDE=0' --case 'v198_no_base_translate:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_BASE_TRANSLATE=0' --case 'v198_no_scaled_translate:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SCALED_TRANSLATE=0' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v198-current-split-kind-ablation --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v198-current-split-kind-ablation/20260708T080302Z_e6f8e2257853_ed29407b47a7_e4a37e139727/`
- Result:
  - Control: 1366 detections, wall p95 1.991603 ms, decode p95 0.288029 ms.
  - No parallelogram: 1356 detections, rejected.
  - No side: 1364 detections, rejected.
  - No base-translate: 1360 detections, rejected.
  - No scaled-translate: 1364 detections, rejected.
- Decision:
  - Reject. Every split family still contributes to the 1366 requirement; no three-repeat proof was run because no selector preserved detections.
  - Failed-local speed work cannot be deletion/pruning of current split families unless paired with a replacement that recovers the lost detections.

## V197 - tunable partial-heavy bitset routing

- Status: rejected code probe; code reverted.
- Code shape:
  - Replace the fixed V196 cutoff with opt-in `FASTEDGE_V197_PARTIAL_HEAVY_BITSET=1`.
  - Add thresholds:
    - `FASTEDGE_V197_PARTIAL_HEAVY_MIN`, default 24.
    - `FASTEDGE_V197_PARTIAL_HEAVY_RATIO_NUM`, default 4.
    - `FASTEDGE_V197_PARTIAL_HEAVY_RATIO_DEN`, default 3.
    - `FASTEDGE_V197_PARTIAL_HEAVY_ZERO_FULL_MIN`, default 16.
  - Keep `FASTEDGE_V196_PARTIAL_HEAVY_BITSET=1` as an alias for the default V196 shape during the test only.
- CM5 sweep command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v197_sweep_control:' --case 'v197_default:FASTEDGE_V197_PARTIAL_HEAVY_BITSET=1' --case 'v197_min48:FASTEDGE_V197_PARTIAL_HEAVY_BITSET=1,FASTEDGE_V197_PARTIAL_HEAVY_MIN=48,FASTEDGE_V197_PARTIAL_HEAVY_ZERO_FULL_MIN=48' --case 'v197_min64:FASTEDGE_V197_PARTIAL_HEAVY_BITSET=1,FASTEDGE_V197_PARTIAL_HEAVY_MIN=64,FASTEDGE_V197_PARTIAL_HEAVY_ZERO_FULL_MIN=64' --case 'v197_zero32_only:FASTEDGE_V197_PARTIAL_HEAVY_BITSET=1,FASTEDGE_V197_PARTIAL_HEAVY_MIN=9999,FASTEDGE_V197_PARTIAL_HEAVY_ZERO_FULL_MIN=32' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v197-partial-heavy-sweep --allow-fail`
- Sweep artifact:
  - `metrics/cm5-fastedge-runs-v197-partial-heavy-sweep/20260708T075543Z_e6f8e2257853_5c61bb255ac1_5a3a65098154/`
- Sweep result:
  - All cases preserved 1366 detections.
  - One-repeat wall p95:
    - Control: 2.073182 ms.
    - Default/V196 shape: 2.083025 ms.
    - Min48: 1.828167 ms.
    - Min64: 1.825319 ms.
    - Zero32-only: 1.783453 ms.
- CM5 zero32 proof command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v197_control:' --case 'v197_zero32_only:FASTEDGE_V197_PARTIAL_HEAVY_BITSET=1,FASTEDGE_V197_PARTIAL_HEAVY_MIN=9999,FASTEDGE_V197_PARTIAL_HEAVY_ZERO_FULL_MIN=32' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v197-zero32-proof --allow-fail`
- Zero32 proof artifact:
  - `metrics/cm5-fastedge-runs-v197-zero32-proof/20260708T075559Z_e6f8e2257853_5c61bb255ac1_5a3a65098154/`
- Zero32 proof result:
  - Both cases preserved 1366 detections.
  - Control wall p95: 1.802187 / 1.838619 / 1.829918 ms; mean 1.823575 ms.
  - Zero32-only wall p95: 1.760139 / 1.830280 / 1.858439 ms; mean 1.816286 ms.
  - Mean `emit_trace_cc_runs` p95 was effectively tied: control 0.950506 ms, zero32-only 0.948589 ms.
  - Mean `trace_publish` p95 slightly worsened: control 0.614733 ms, zero32-only 0.616300 ms.
- CM5 default-shape proof command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v197_default_control:' --case 'v197_default_partial_heavy:FASTEDGE_V197_PARTIAL_HEAVY_BITSET=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v197-default-proof --allow-fail`
- Default proof artifact:
  - `metrics/cm5-fastedge-runs-v197-default-proof/20260708T075633Z_e6f8e2257853_5c61bb255ac1_5a3a65098154/`
- Default proof result:
  - Both cases preserved 1366 detections.
  - Control wall p95: 1.798992 / 1.805020 / 1.773750 ms; mean 1.792587 ms.
  - Default partial-heavy wall p95: 1.912107 / 2.061381 / 2.132739 ms; mean 2.035409 ms.
- Decision:
  - Reject and revert. The stricter zero32-only route was too small to matter, and the broader default route failed the later three-repeat proof.
  - Useful lesson: composition-based bitset routing can move the intended work, but routing to bitset also shifts scan/publish costs and is not a stable standalone p95 fix.

## V196 - partial-heavy bitset routing

- Status: rejected/candidate code probe; code reverted with V197 after failed reruns.
- Code shape:
  - Add opt-in `FASTEDGE_V196_PARTIAL_HEAVY_BITSET=1`.
  - In the existing no-support slab-bitset hybrid branch, keep vector-slab routing for `active_cells <= FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` unless the selected band is partial-heavy:
    - `partial >= 24 && partial * 4 >= active * 3`, or
    - `full == 0 && partial >= 16`.
- CM5 speed command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v196_control:' --case 'v196_partial_heavy_bitset:FASTEDGE_V196_PARTIAL_HEAVY_BITSET=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v196-partial-heavy-bitset --allow-fail`
- Speed artifact:
  - `metrics/cm5-fastedge-runs-v196-partial-heavy-bitset/20260708T075245Z_e6f8e2257853_ec49168e3aad_d96939925f05/`
- Speed result:
  - Both cases preserved 1366 detections, `trace_roi_avg=21.936`, `trace_roi_max=43`.
  - Control wall p95: 2.136183 / 2.349775 / 2.094439 ms; mean 2.193466 ms.
  - V196 wall p95: 2.049676 / 1.799563 / 1.940292 ms; mean 1.929844 ms.
  - Mean `emit_trace_cc_runs` p95 improved: 1.283870 -> 1.060039 ms.
  - Mean `trace_publish` p95 improved: 0.962150 -> 0.733599 ms.
- Profile command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v196_profile_control:FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --case 'v196_profile_partial_heavy_bitset:FASTEDGE_V196_PARTIAL_HEAVY_BITSET=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v196-partial-heavy-bitset-profile --allow-fail`
- Profile artifact:
  - `metrics/cm5-fastedge-runs-v196-partial-heavy-bitset-profile/20260708T075320Z_e6f8e2257853_ec49168e3aad_d96939925f05/`
- Profile result:
  - Both cases preserved 1366 detections.
  - Routing moved work as intended:
    - `trace_emit_slab_vec_active_cells` p95: 1938.600 -> 393.600.
    - `trace_emit_slab_bitset_active_cells` p95: 31.050 -> 1960.450.
    - Total `trace_emit_active_cells` p95 stayed 2070.450.
    - Total `trace_emit_row_runs` p95 stayed 9615.150.
- Decision:
  - Do not promote. The first speed artifact was promising and proved the direction can move emit/publish, but V197 reran the same broad default shape and it regressed badly.
  - Treat this as evidence for future routing/per-frame analysis, not a stable baseline.

## V195 - vector-slab config gate cleanup

- Status: rejected code probe; code reverted.
- Code shape:
  - Add opt-in `FASTEDGE_V195_SLAB_CONFIG_GATES=1`.
  - In `emit_threshold_active_cell_slab_run_entries`, use the already-built `ThresholdActiveCellRowRunEmitConfig` fields `auto_group_max` and `group_same_cutoff` instead of rereading `active_cell_auto_group_max()` and `row_threshold_group_same_cutoff_enabled()` inside the vector-slab emitter.
- Why testing:
  - V193 was intended to test this but accidentally patched the non-slab row-entry helper instead.
  - The bitset slab emitter already uses the config fields; this checked whether making the vector-slab emitter consistent removed hot-path overhead.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v195_control:' --case 'v195_slab_config_gates:FASTEDGE_V195_SLAB_CONFIG_GATES=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v195-slab-config-gates --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v195-slab-config-gates/20260708T074922Z_e6f8e2257853_d55d744c20bf_e1e1940d8841/`
- Result:
  - Both cases preserved 1366 detections, `trace_roi_avg=21.936`, `trace_roi_max=43`, and detection-set diffs were empty.
  - Control wall p95: 1.752592 / 1.763531 / 2.087648 ms; mean 1.867924 ms.
  - Opt-in wall p95: 1.947989 / 1.869353 / 2.327573 ms; mean 2.048305 ms.
  - Control `emit_trace_cc_runs` p95: 0.936617 / 0.937923 / 1.054553 ms.
  - Opt-in `emit_trace_cc_runs` p95: 0.968212 / 0.948161 / 1.436768 ms.
  - Control `trace_publish` p95: 0.597680 / 0.608770 / 0.718884 ms.
  - Opt-in `trace_publish` p95: 0.701956 / 0.658274 / 0.853849 ms.
- Decision:
  - Reject and revert. The intended vector-slab cleanup preserved outputs but worsened the exact stages we need to reduce.
  - This closes the V193 mistake: config-gate consistency is not a useful p95 lever here.

## V194 - hoist empty active-band skip

- Status: rejected code probe; code reverted.
- Code shape:
  - Add opt-in `FASTEDGE_V194_HOIST_EMPTY_BAND_SKIP=1`.
  - In `ThresholdActiveCellBandEntryRunLabeler::build_label_streaming_with_events`, after active cells are selected and before the no-support publish branches, skip empty active-cell bands using the existing `skip_empty_active_cell_band` helper when `stream_support_filter.is_none()` and `FASTEDGE_DIRECT_SKIP_EMPTY_ACTIVE_BANDS=1`.
- Why testing:
  - Schrodinger identified that the vector-slab branch would otherwise call `emit_threshold_active_cell_slab_run_entries` on empty bands.
  - This was a work-shape probe, not another parser/drain microprobe.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v194_control:' --case 'v194_hoist_empty_band_skip:FASTEDGE_V194_HOIST_EMPTY_BAND_SKIP=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v194-hoist-empty-band-skip --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v194-hoist-empty-band-skip/20260708T074255Z_e6f8e2257853_e7725d113e15_b0deff937e04/`
- Result:
  - Both cases preserved 1366 detections, `trace_roi_avg=21.936`, `trace_roi_max=43`, and detection-set diffs were empty.
  - Control wall p95: 1.991341 / 1.856710 / 1.960733 ms; mean 1.936261 ms.
  - Hoisted-skip wall p95: 1.738206 / 1.837537 / 2.121441 ms; mean 1.899061 ms.
  - Control `emit_trace_cc_runs` p95: 0.999609 / 0.986670 / 1.005770 ms.
  - Hoisted-skip `emit_trace_cc_runs` p95: 0.908570 / 1.055768 / 1.102010 ms.
  - Counter sanity on repeat 1 showed no new skipped work under current defaults:
    - `trace_empty_active_band_skip_count`: 26 for both control and hoisted-skip.
    - `trace_empty_active_row_skip_count`: 416 for both control and hoisted-skip.
- Decision:
  - Reject and revert. The apparent small mean wall p95 improvement is not credible because the existing default bitset branch already catches empty no-support bands before vector-slab work.
  - The probe did not materially alter the default work shape; future empty-band work should first prove a non-bitset/vector route is actually receiving empty bands.

## V193 - row-emitter config gate retest

- Status: rejected code probe; code reverted.
- Code shape:
  - Add opt-in `FASTEDGE_V193_SLAB_CONFIG_GATES=1`.
  - Intended target was the row-vector slab emitter, but the actual patched location was the non-slab row-run emitter's local `auto_group_max` / `row_group_same_cutoff` reads.
  - The control path used the existing env helper reads; the opt-in path used the already-built `ThresholdActiveCellRowRunEmitConfig` fields.
- Why testing:
  - V116 cached these gates for one row-emitter path, but current inspection showed a similar inconsistency remained elsewhere.
  - This was meant as a tiny behavior-preserving cleanup before bigger row-fill work.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v193_control:' --case 'v193_slab_config_gates:FASTEDGE_V193_SLAB_CONFIG_GATES=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v193-slab-config-gates --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v193-slab-config-gates/20260708T073909Z_e6f8e2257853_f57593c6429a_c7313ebb0ffc/`
- Result:
  - Both cases preserved 1366 detections, `trace_roi_avg=21.936`, `trace_roi_max=43`, and detection-set diffs were empty.
  - Control wall p95: 2.139442 / 1.857144 / 1.815482 ms; mean 1.937356 ms.
  - Opt-in wall p95: 2.143743 / 1.976814 / 1.901954 ms; mean 2.007504 ms.
  - Control `emit_trace_cc_runs` p95: 1.271262 / 1.002966 / 1.060835 ms.
  - Opt-in `emit_trace_cc_runs` p95: 1.191335 / 1.083981 / 1.035135 ms.
- Decision:
  - Reject and revert. The opt-in preserved output but did not improve p95, and because the patch hit the non-slab emitter it should not be treated as evidence for the intended row-vector slab cleanup.
  - Do not promote and do not keep the env gate.

## V192 - publish-tail correlation and serial two-range sanity

- Status: diagnostic plus rejected code speed probe; code reverted.
- Code shape:
  - Diagnostic: analyze `V189` per-image `summary.csv` counters against `detect_us`, `emit_trace_cc_runs_us`, `trace_publish_us`, `trace_publish_row_emit_us`, and `trace_slab_cell_fill_us`.
  - Probe: add opt-in `FASTEDGE_V192_SERIAL_TWO_RANGE_PUBLISH=1` in `TraceLabeledRowrunTwoRangePublisher::publish`, replacing the default `rayon::join` top/bottom publish with sequential top then bottom publish.
- Why testing:
  - V189 showed two different tails:
    - Normal row-fill work tracks active cells tightly.
    - Worst frames `n3`, `n13`, and `m3` have huge `trace_publish_unaccounted` while child top/bottom publish, row emit, and row label are small.
  - The two-range publisher times the top/bottom child closures internally but `trace_publish` wraps the outer `rayon::join`, so a large outer-minus-child gap points at scheduling/wait/unmeasured join overhead rather than slab-fill itself.
- Diagnostic result:
  - Correlation against `trace_publish_row_emit_us`:
    - `trace_emit_active_cells`: Pearson 0.967, Spearman 0.965.
    - `trace_emit_slab_vec_active_cells`: Pearson 0.953, Spearman 0.964.
    - `trace_emit_raw_mixed_masks`: Pearson 0.952, Spearman 0.943.
    - `trace_emit_single_bitmask16_rows`: Pearson 0.932, Spearman 0.901.
  - Correlation against `trace_slab_cell_fill_us`:
    - `trace_emit_active_cells`: Pearson 0.969, Spearman 0.974.
    - `trace_emit_slab_vec_active_cells`: Pearson 0.959, Spearman 0.974.
    - `trace_emit_raw_mixed_masks`: Pearson 0.958, Spearman 0.952.
  - Worst `trace_publish_unaccounted` frames from V189:
    - `n3`: `trace_publish_unaccounted=3.778 ms`, `trace_publish=3.984 ms`, `row_emit=0.137 ms`, `row_label=0.034 ms`, `runs=3015`, `active=667`.
    - `n13`: `trace_publish_unaccounted=2.453 ms`, `trace_publish=2.615 ms`, `row_emit=0.103 ms`, `row_label=0.027 ms`, `runs=2498`, `active=501`.
    - `m3`: `trace_publish_unaccounted=1.626 ms`, `trace_publish=1.856 ms`, `row_emit=0.148 ms`, `row_label=0.046 ms`, `runs=5755`, `active=825`.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v192_control:' --case 'v192_serial_two_range_publish:FASTEDGE_V192_SERIAL_TWO_RANGE_PUBLISH=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v192-serial-two-range-publish --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v192-serial-two-range-publish/20260708T073408Z_e6f8e2257853_9ae67da76c34_73961a0a9eed/`
- Result:
  - Both cases preserved 1366 detections, `trace_roi_avg=21.936`, `trace_roi_max=43`, and detection-set diffs were empty.
  - Control wall p95: 1.758388 / 2.322669 / 1.856947 ms; mean 1.979335 ms.
  - Serial wall p95: 2.116482 / 2.036080 / 2.017090 ms; mean 2.056551 ms.
  - Control `emit_trace_cc_runs` p95: 0.911518 / 1.489758 / 0.938623 ms.
  - Serial `emit_trace_cc_runs` p95: 1.185830 / 1.097484 / 1.126949 ms.
  - Control `trace_publish` p95: 0.617525 / 1.083816 / 0.617098 ms.
  - Serial `trace_publish` p95: 0.845289 / 0.780159 / 0.808394 ms.
- Decision:
  - Reject and revert always-serial publish. It reduced the extreme control outlier shape but made the normal case consistently slower and did not improve 3-run p95.
  - The useful finding is that the tail has two modes:
    - Active-cell/row-fill mode, where reducing active cells or span-16/grouped row work is still the real target.
    - Publish scheduling mode on small-ish frames (`n3`, `n13`, `m3`), where unconditional serial is too expensive but adaptive scheduling might be worth a carefully gated V193 if it can target only low-active/low-run cases.
  - V193 should either test a narrow adaptive serial gate based on active-cell/run count before the `rayon::join`, or skip scheduling and attack the row-fill mode directly.

## V191 - slab-row append drain

- Status: rejected code speed probe; code reverted.
- Code shape:
  - Add opt-in `FASTEDGE_V191_SLAB_APPEND_DRAIN=1`.
  - In `append_slab_rows_bulk`, use `runs.append(row)` instead of `runs.extend_from_slice(row.as_slice()); row.clear()` after the existing exact pre-reserve and while preserving row order/offsets.
- Why testing:
  - V189 showed `trace_slab_scan` is smaller than cell fill but still measurable under profiling.
  - Kepler identified the slab-row drain copy as a low-risk way to test whether row drain/copy contributes to the `emit_trace_cc_runs`/`trace_publish` tail.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v191_control:' --case 'v191_slab_append_drain:FASTEDGE_V191_SLAB_APPEND_DRAIN=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v191-slab-append-drain --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v191-slab-append-drain/20260708T072741Z_e6f8e2257853_51eebac6ae2a_972267537940/`
- Result:
  - Both cases preserved 1366 detections, `trace_roi_avg=21.936`, `trace_roi_max=43`, and detection-set diffs were empty.
  - Control wall p95: 2.014180 / 1.771405 / 1.873064 ms; mean 1.886216 ms.
  - Append-drain wall p95: 1.892833 / 2.047470 / 2.176979 ms; mean 2.039094 ms.
  - Control `emit_trace_cc_runs` p95: 1.084242 / 0.929809 / 0.950791 ms.
  - Append-drain `emit_trace_cc_runs` p95: 1.045284 / 1.189375 / 1.328117 ms.
  - Control `trace_publish` p95: 0.667255 / 0.618201 / 0.610642 ms.
  - Append-drain `trace_publish` p95: 0.703574 / 0.735535 / 1.053507 ms.
- Decision:
  - Reject and revert. Moving row data with `Vec::append` did not improve the target stages and worsened two of three repeats.
  - The drain/copy shape is not the easy lever. V192 should prefer either deeper per-frame correlation of vector-slab active-cell/run counts versus tails, or a more direct row-fill reduction that changes how much span-16/grouped work is performed rather than how rows are drained.

## V190 - hoist same-cutoff grouped-row unroll gate

- Status: rejected code speed probe; code reverted.
- Code shape:
  - Add opt-in `FASTEDGE_V190_HOIST_SAME_CUTOFF_UNROLL=1`.
  - In the vector-slab and bitset-slab grouped same-cutoff row-read path, preload `FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS` once per emitter and pass the boolean into a helper instead of checking the unroll env gate inside every grouped row read.
  - Preserve the existing old helper as the control path.
- Why testing:
  - V189 counters showed p95 work includes about 7489 grouped-mask rows, so removing a static env-gate check from the grouped row-read loop had a plausible small ceiling.
  - This was a narrow output-preserving probe after rejecting larger structural drain changes in V188.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v190_control:' --case 'v190_hoist_same_cutoff_unroll:FASTEDGE_V190_HOIST_SAME_CUTOFF_UNROLL=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v190-hoist-same-cutoff-unroll --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v190-hoist-same-cutoff-unroll/20260708T072422Z_e6f8e2257853_8344d1fc3d90_726df69597fe/`
- Result:
  - Both cases preserved 1366 detections, `trace_roi_avg=21.936`, `trace_roi_max=43`, and detection-set diffs were empty.
  - Control wall p95: 1.848801 / 1.747414 / 1.783365 ms; mean 1.793193 ms.
  - Hoisted wall p95: 2.425271 / 2.084936 / 1.695357 ms; mean 2.068521 ms.
  - Control `emit_trace_cc_runs` p95: 0.931163 / 0.892193 / 0.964392 ms.
  - Hoisted `emit_trace_cc_runs` p95: 1.400791 / 1.122520 / 0.895291 ms.
  - Control `trace_publish` p95: 0.614162 / 0.579763 / 0.598837 ms.
  - Hoisted `trace_publish` p95: 0.949156 / 0.708811 / 0.583588 ms.
- Decision:
  - Reject and revert. The source-level simplification did not help the generated hot path; two of three hoisted repeats worsened exactly the target stages.
  - Next useful direction should either test a larger drain/copy change such as `Vec::append` for slab-row drain or collect deeper per-frame correlation for vector-slab active cells/runs versus row-emission tails before editing.

## V189 - row-stage emit and label counter refresh

- Status: completed diagnostic; no detector behavior change.
- Code shape:
  - Run the current reverted baseline with existing row-stage profile, emit detail counters, and V179 label operation counters.
  - No source change beyond the V188 revert.
- Why testing:
  - V188 moved drain/label structure but failed baked proof.
  - Before the next code probe, refresh the current work shape for `emit_trace_cc_runs`, `trace_publish`, row emit, row label, emit counters, and label counters.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v189_label_emit_counters:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v189-label-emit-counters --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v189-label-emit-counters/20260708T071939Z_e6f8e2257853_ed29407b47a7_e4a37e139727/`
- Result:
  - Preserved 1366 detections and `trace_roi_avg=21.936`, `trace_roi_max=43`.
  - Counter/profile timing is inflated and is not a baseline speed comparison:
    - `detect_wall` p95: 2.512252 ms.
    - `emit_trace_cc_runs` p95: 1.451223 ms.
    - `trace_publish` p95: 1.014831 ms.
    - `trace_publish_row_emit` p95: 0.451888 ms.
    - `trace_publish_row_label` p95: 0.099425 ms.
    - `trace_slab_cell_fill` p95: 0.400503 ms.
    - `trace_slab_scan` p95: 0.050847 ms.
    - `trace_relabel` p95: 0.187281 ms.
  - P95 work counters:
    - `trace_emit_single_bitmask16_rows`: 15088.800.
    - `trace_emit_grouped_mask_rows`: 7488.800.
    - `trace_emit_raw_mixed_masks`: 12488.850.
    - `trace_emit_row_runs`: 9615.150.
    - `trace_label_previous_scan_count`: 9217.950.
    - `trace_label_overlap_count`: 9217.950.
    - `trace_label_union_count`: 370.050.
- Decision:
  - Label scanning exists but row-label timing is not the dominant bucket, so the next code probe should target row-vector slab emit/read/fill before deeper label specialization.
  - V190 should test a narrow grouped same-cutoff read cleanup or another output-preserving row-vector slab hot-path reduction, then verify with a paired 3-run CM5 A/B.

## V188 - fused slab drain plus immediate row labeling

- Status: rejected code speed probe; code reverted.
- Code shape:
  - Add opt-in/default candidate `FASTEDGE_DIRECT_SLAB_FUSED_LABEL_DRAIN=1`.
  - In the row-vector slab path, leave per-row slab vectors populated after fill, then drain each row into the final run buffer immediately before range-labeling that row.
  - Intended to remove the separate slab-row bulk drain from `emit_trace_cc_runs`/`trace_publish` without changing active-cell selection, run contents, or downstream decode.
- Why testing:
  - V187 showed mask-prep grid specialization had too little ceiling.
  - Prior row-stage profiles showed `emit_trace_cc_runs` plus `trace_publish` still carry the regular-path tail, and this probe targeted publish/drain structure while keeping the existing cell-major slab fill.
- CM5 commands:
  - Opt-in A/B: `scripts/cm5-one-pass-detector-test.sh --case 'v188_default:' --case 'v188_fused_slab_drain:FASTEDGE_DIRECT_SLAB_FUSED_LABEL_DRAIN=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v188-fused-slab-drain --allow-fail`
  - Baked proof: `scripts/cm5-one-pass-detector-test.sh --case 'v188_baked_default:' --case 'v188_fused_off:FASTEDGE_DIRECT_SLAB_FUSED_LABEL_DRAIN=0' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v188-fused-slab-drain-baked --allow-fail`
  - No-build rerun: `scripts/cm5-one-pass-detector-test.sh --case 'v188_baked_default_rerun:' --case 'v188_fused_off_rerun:FASTEDGE_DIRECT_SLAB_FUSED_LABEL_DRAIN=0' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v188-fused-slab-drain-baked-rerun --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v188-fused-slab-drain/20260708T071211Z_e6f8e2257853_3379d4d69b42_a873d97db193/`
  - `metrics/cm5-fastedge-runs-v188-fused-slab-drain-baked/20260708T071403Z_e6f8e2257853_096bf9fe71a3_8c7041be4922/`
  - `metrics/cm5-fastedge-runs-v188-fused-slab-drain-baked-rerun/20260708T071605Z_e6f8e2257853_096bf9fe71a3_8c7041be4922/`
- Result:
  - All V188 cases preserved 1366 detections and `trace_roi_avg=21.936`, `trace_roi_max=43`.
  - Opt-in A/B initially looked mildly useful:
    - Default wall p95: 2.058460 / 1.943903 / 1.861571 ms; mean 1.954645 ms.
    - Fused wall p95: 1.863199 / 1.880501 / 1.951628 ms; mean 1.898443 ms.
    - Fused lowered `trace_publish` p95 from 0.749631 / 0.702767 / 0.610384 ms to 0.666520 / 0.638060 / 0.635327 ms.
  - Baked proof did not hold:
    - Baked-default wall p95: 2.657813 / 1.898601 / 2.160232 ms; mean 2.238882 ms.
    - Explicit-off wall p95: 2.138391 / 2.195657 / 1.882329 ms; mean 2.072126 ms.
    - The first baked repeat regressed exactly in `emit_trace_cc_runs` and `trace_publish`.
  - No-build rerun still did not prove a default win:
    - Baked-default wall p95: 1.847639 / 1.920071 / 2.071911 ms; mean 1.946540 ms.
    - Explicit-off wall p95: 1.829334 / 1.927277 / 1.963879 ms; mean 1.906830 ms.
- Decision:
  - Reject and revert. This preserved outputs, but the baked/no-build checks contradicted the initial opt-in win.
  - Do not keep the env default or fused drain helper. The current working baseline remains V123 plus explicitly kept diagnostics/default cleanups.
  - Next useful direction should use the V179 label counters and V172/V173 row-emitter attribution to attack `emit_trace_cc_runs` directly, preferably by reducing row-vector slab fill/control work or row-label overlap scanning instead of moving drain structure around.

## V187 - tile32/cell16 grid specialization

- Status: rejected code speed probe; code reverted.
- Code shape:
  - Add opt-in `FASTEDGE_V187_TILE32_CELL16_GRID=1`.
  - In `CellStatsTileGridBuilder::build`, specialize exactly tile32/cell16 regular `(0,0)` and shifted `(16,16)` grids by filling tile stats directly from the existing cell stats, then call the existing `GridMeanSmoother` unchanged.
  - Preserve the same `means`, `backgrounds`, `ranges`, and `mins` contract; do not touch active-cell selection, CC emit, publish, or decode.
- Why testing:
  - Halley identified this as a low-risk mask-prep/grid probe.
  - In V186/V187 stage summaries, `mask_regular_grid` and `mask_shifted_grid` each sit around 0.056 ms p95, smaller than cell stats but still measurable.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v187_default:' --case 'v187_tile32_cell16_grid:FASTEDGE_V187_TILE32_CELL16_GRID=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v187-tile32-cell16-grid --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v187-tile32-cell16-grid/20260708T070600Z_e6f8e2257853_654b9723e55c_36213312b236/`
- Result:
  - Both cases preserved 1366 detections and `trace_roi_avg=21.936`, `trace_roi_max=43`.
  - Default wall p95: 1.745527 / 1.974383 / 1.802319 ms; mean 1.840743 ms.
  - Specialized wall p95: 1.937201 / 1.901637 / 2.002657 ms; mean 1.947165 ms.
  - Default `mask_regular_grid` p95: 0.056000 / 0.057000 / 0.056150 ms.
  - Specialized `mask_regular_grid` p95: 0.054000 / 0.054000 / 0.053150 ms.
  - Default `mask_shifted_grid` p95: 0.056000 / 0.056000 / 0.056000 ms.
  - Specialized `mask_shifted_grid` p95: 0.053000 / 0.054000 / 0.054000 ms.
  - Default `mask_prep` p95: 0.368435 / 0.371206 / 0.368125 ms.
  - Specialized `mask_prep` p95: 0.389276 / 0.398358 / 0.396946 ms.
- Decision:
  - Reject and revert. The grid slices improved only a few microseconds, while the full detector and mask p95 regressed.
  - The next larger-ceiling candidate was V188 fused slab drain plus immediate row labeling, because it targets `trace_publish` without changing the existing cell-major slab fill.

## V186 - eight-cell NEON cell16 stats

- Status: rejected code speed probe; code reverted.
- Code shape:
  - Add opt-in `FASTEDGE_V186_CELL16_EIGHT_STATS=1`.
  - In the aarch64 `fill_cell16_stats_neon` path, process eight adjacent 16x16 cells per helper call before falling back to the existing four/two/single-cell kernels.
  - Preserve the exact `cell_sums`, `cell_mins`, and `cell_maxs` contract feeding the same regular/shifted tile grids.
- Why testing:
  - V185 and current stage summaries showed `mask_cell_stats` is the largest mask-prep substage: default p95 around 0.226-0.235 ms in the V186 paired run.
  - The tile grids are smaller, around 0.056 ms p95 each, so a cell-stat kernel win had the better ceiling.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v186_default:' --case 'v186_cell16_eight_stats:FASTEDGE_V186_CELL16_EIGHT_STATS=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v186-cell16-eight-stats --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v186-cell16-eight-stats/20260708T070045Z_e6f8e2257853_a5518ecb21f6_4112fad9059b/`
- Result:
  - Both cases preserved 1366 detections and `trace_roi_avg=21.936`, `trace_roi_max=43`.
  - Default wall p95: 1.841954 / 1.786656 / 1.751978 ms; mean 1.793529 ms.
  - Eight-cell wall p95: 2.188600 / 2.007621 / 2.162220 ms; mean 2.119480 ms.
  - Default `mask_cell_stats` p95: 0.225850 / 0.234950 / 0.227100 ms.
  - Eight-cell `mask_cell_stats` p95: 0.294300 / 0.298650 / 0.417050 ms.
  - Default `mask_prep` p95: 0.379244 / 0.367598 / 0.372255 ms.
  - Eight-cell `mask_prep` p95: 0.447732 / 0.455665 / 0.551003 ms.
- Decision:
  - Reject and revert. The wider kernel likely creates too much register pressure/spilling on Cortex-A76; it made the exact target substage slower.
  - Next useful direction: V188 should test Lagrange's fused slab drain plus immediate row labeling, with a larger ceiling because it targets `trace_publish`.

## V185 - row-major direct vector-slab emitter

- Status: rejected code speed probe; code reverted.
- Code shape:
  - Add opt-in `FASTEDGE_DIRECT_SLAB_ROW_MAJOR_EMIT=1`.
  - For the row-vector slab hybrid case, emit each image row directly into the final run vector instead of filling per-row temporary vectors and draining them afterward.
  - Preserve left-to-right pending-merge semantics and row offsets for downstream row labeling.
- Why testing:
  - V172/V173 showed the row-vector slab path owns the row-run p95 tail and much of its time is loop/control/unaccounted work.
  - The direct row-major shape was meant to remove `slab_rows` clear/reserve/scan/drain overhead without changing downstream CC data.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v185_default:' --case 'v185_row_major_vec_slab:FASTEDGE_DIRECT_SLAB_ROW_MAJOR_EMIT=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v185-row-major-vec-slab --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v185-row-major-vec-slab/20260708T065302Z_e6f8e2257853_4befe0c7b635_40d5984db625/`
- Result:
  - Both cases preserved 1366 detections and `trace_roi_avg=21.936`, `trace_roi_max=43`.
  - Default wall p95: 1.872541 / 1.953068 / 1.829226 ms; mean 1.884945 ms.
  - Row-major wall p95: 2.238232 / 2.022516 / 2.081193 ms; mean 2.113980 ms.
  - Default `emit_trace_cc_runs` p95: 1.049134 / 1.065165 / 0.943058 ms.
  - Row-major `emit_trace_cc_runs` p95: 1.184892 / 1.138478 / 1.156595 ms.
  - Default `trace_publish` p95: 0.621411 / 0.738753 / 0.595442 ms.
  - Row-major `trace_publish` p95: 0.884812 / 0.822924 / 0.818666 ms.
- Decision:
  - Reject and revert. Direct row-major preserved output count but repeated active-cell traversal per row increased row emission and publish timing.
  - Next useful direction should avoid per-row repeated cell classification. Later candidates should reduce mask-prep/grid setup overhead or make the existing vector-slab path cheaper without changing its cell-major traversal shape.

## V184 - full-cell batching in row-vector slab emitter

- Status: rejected code speed probe; code reverted.
- Code shape:
  - Add opt-in `FASTEDGE_DIRECT_SLAB_FULL_CELL_BATCH=1`.
  - In `emit_threshold_active_cell_slab_run_entries`, batch strictly consecutive full-cell active entries that are already mergeable under the same `merge_gap`, then push one wider interval per row.
  - Preserve profile accounting by counting the original full cells.
- Why testing:
  - Prior diagnostics showed row-vector slab loop/control work dominates more than any single bit-read helper.
  - Full cells are simple, row-wide repeated work and can be batched without changing the pending-merge semantics if only consecutive mergeable entries are grouped.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v184_default:' --case 'v184_full_cell_batch:FASTEDGE_DIRECT_SLAB_FULL_CELL_BATCH=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v184-full-cell-batch --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v184-full-cell-batch/20260708T064452Z_e6f8e2257853_d78249624b13_570f737ee7d8/`
- Result:
  - Both cases preserved 1366 detections and `trace_roi_avg=21.936`, `trace_roi_max=43`.
  - Default wall p95: 2.078191 / 1.819648 / 1.880252 ms; mean 1.926030 ms.
  - Full-cell batch wall p95: 1.995009 / 1.971946 / 1.908567 ms; mean 1.958507 ms.
- Decision:
  - Reject and revert. The first repeat improved, but the 3-run mean regressed and the candidate did not materially improve `emit_trace_cc_runs`/wall.
  - V185 should target the larger structural row-major direct vector-slab emitter instead of another small full-cell/pending tweak.

## V183 - active-cell grouping and cap32 combined retest

- Status: rejected env probe; no source behavior change.
- Code shape:
  - After discovering V182's no-env baked proof was invalidated by `tools/fastedge-env` still defaulting `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=8`, retest the real live default against explicit cap/group combinations.
  - Cases:
    - Real live default: cap8/group8.
    - `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32`.
    - `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32,EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4`.
    - `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32,FASTEDGE_DIRECT_ROW_GROUP_SAME_CUTOFF=0`.
- Why testing:
  - V183's first group sweep suggested group4 might beat group8, but that sweep still used live cap8 unless cap was explicitly overridden.
  - Need a combined check before changing live defaults.
- CM5 commands:
  - First group sweep: `scripts/cm5-one-pass-detector-test.sh --case 'v183_group8_default:' --case 'v183_group0:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=0' --case 'v183_group4:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4' --case 'v183_no_same:FASTEDGE_DIRECT_ROW_GROUP_SAME_CUTOFF=0' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v183-active-group-sweep --allow-fail`
  - Group verify: `scripts/cm5-one-pass-detector-test.sh --case 'v183_group8_default:' --case 'v183_group4:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4' --case 'v183_no_same:FASTEDGE_DIRECT_ROW_GROUP_SAME_CUTOFF=0' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v183-active-group-verify --allow-fail`
  - Combined verify: `scripts/cm5-one-pass-detector-test.sh --case 'v183_default_env:' --case 'v183_cap32_group8:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32' --case 'v183_cap32_group4:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32,EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4' --case 'v183_cap32_no_same:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32,FASTEDGE_DIRECT_ROW_GROUP_SAME_CUTOFF=0' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v183-combined-defaults-verify --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v183-active-group-sweep/20260708T063916Z_e6f8e2257853_9d77568fc271_b808dee14043/`
  - `metrics/cm5-fastedge-runs-v183-active-group-verify/20260708T063929Z_e6f8e2257853_9d77568fc271_b808dee14043/`
  - `metrics/cm5-fastedge-runs-v183-combined-defaults-verify/20260708T064025Z_e6f8e2257853_9d77568fc271_b808dee14043/`
- Result:
  - All V183 cases preserved 1366 detections and `trace_roi_avg=21.936`, `trace_roi_max=43`.
  - Group-only verify wall p95:
    - Default group8/cap8: 2.024564 / 2.262790 / 2.327027 ms; mean 2.204794 ms.
    - Group4/cap8: 2.131093 / 1.867793 / 1.859963 ms; mean 1.952950 ms.
    - No same-cutoff grouping/cap8: 1.874338 / 1.900562 / 2.162769 ms; mean 1.979223 ms.
  - Combined verify wall p95:
    - Real live default cap8/group8: 1.905600 / 1.792862 / 1.915006 ms; mean 1.871156 ms.
    - Cap32/group8: 2.233518 / 2.180161 / 1.746580 ms; mean 2.053420 ms.
    - Cap32/group4: 1.782862 / 1.905427 / 2.081588 ms; mean 1.923292 ms.
    - Cap32/no-same: 1.817896 / 2.001874 / 1.943364 ms; mean 1.921045 ms.
- Decision:
  - Reject. Group4 looked good against one noisy default set, but the combined compare did not beat the real live cap8/group8 default.
  - Do not change `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX`, `FASTEDGE_DIRECT_ROW_GROUP_SAME_CUTOFF`, or `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV`.
  - V184 should move away from env retuning and target a code-path reduction in row-vector slab emit/publish or a stronger upstream work-shape change.

## V182 - slab row capacity divisor cap32 probe

- Status: rejected env/default probe; fallback code reverted.
- Code shape:
  - Test `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32` against the live default cap8.
  - Initially changed `threshold_active_cell_slab_row_cap_divisor()` fallback from 8 to 32, but later discovered `tools/fastedge-env` still installs `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=8`, so the no-env baked proof did not exercise cap32.
  - Reverted the Rust fallback to 8 and did not change `tools/fastedge-env`.
- Why testing:
  - V179/V180/V181 showed the row-label branch itself is too small/noisy and emitted row-run shape did not change under gap fill.
  - The row-vector slab path repeatedly clears/reserves `slab_rows` per band; a smaller default capacity hint can reduce allocator/cache pressure while preserving the exact run stream.
- CM5 commands:
  - Sweep: `scripts/cm5-one-pass-detector-test.sh --case 'v182_cap8_default:' --case 'v182_cap16:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=16' --case 'v182_cap32:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32' --case 'v182_cap4:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=4' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v182-slab-row-cap-sweep --allow-fail`
  - Verify: `scripts/cm5-one-pass-detector-test.sh --case 'v182_cap8_default:' --case 'v182_cap32:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32' --case 'v182_cap4:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=4' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v182-slab-row-cap-verify --allow-fail`
  - Invalid baked/no-env check: `scripts/cm5-one-pass-detector-test.sh --case 'v182_cap32_baked:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v182-slab-row-cap32-baked --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v182-slab-row-cap-sweep/20260708T063432Z_e6f8e2257853_ed29407b47a7_e4a37e139727/`
  - `metrics/cm5-fastedge-runs-v182-slab-row-cap-verify/20260708T063447Z_e6f8e2257853_ed29407b47a7_e4a37e139727/`
  - `metrics/cm5-fastedge-runs-v182-slab-row-cap32-baked/20260708T063647Z_e6f8e2257853_9d77568fc271_b808dee14043/`
- Result:
  - All V182 cases preserved 1366 detections and `trace_roi_avg=21.936`, `trace_roi_max=43`.
  - One-repeat sweep wall p95:
    - Default cap8: 1.867421 ms.
    - Cap16: 2.363392 ms.
    - Cap32: 1.813546 ms.
    - Cap4: 1.823509 ms.
  - Three-repeat verify wall p95:
    - Default cap8: 1.961712 / 2.134384 / 2.394048 ms; mean 2.163381 ms.
    - Cap32: 1.831565 / 1.894266 / 1.957354 ms; mean 1.894395 ms.
    - Cap4: 2.106871 / 2.065070 / 2.146512 ms; mean 2.106151 ms.
  - The no-env baked result was 1.921574 / 1.943315 / 1.796361 ms p95, but this is not valid evidence for cap32 because live env defaults still installed cap8.
  - Invalid baked key stage p95:
    - `emit_trace_cc_runs`: 1.028271 / 1.051834 / 0.936744 ms.
    - `trace_publish`: 0.644793 / 0.713434 / 0.622631 ms.
    - `decode_post`: 0.308960 / 0.318576 / 0.301403 ms.
- Decision:
  - Reject. The explicit env A/B for cap32 was promising in one verify run, but the no-env baked proof did not actually bake cap32, and V183's combined retest did not support changing the live default.
  - Keep cap8 defaults. The remaining gap is still mainly `emit_trace_cc_runs`/`trace_publish`, not decode or postprocess.

## V181 - ordered-overlap row-label fast path

- Status: rejected code speed probe; code reverted.
- Code shape:
  - Start from V179/V180 reverted baseline.
  - Use V179's observation that `trace_label_previous_scan_count == trace_label_overlap_count` on the regular dataset.
  - Add an ordered-overlap fast loop for the active non-event in-place row labeler that skips the redundant inner overlap predicate after the two-pointer scan has bounded candidates.
  - The first probe used `FASTEDGE_DIRECT_LABEL_ORDERED_OVERLAPS=1`; the baked test removed the opt-in and made the fast loop default.
- Why testing:
  - V179 showed row-label work is dominated by previous-row scans/overlaps, not union/find or bounds updates.
  - If every scanned previous run is already an overlap, the inner overlap check is hot dead work and should be cheaper to remove than changing the emitted run shape.
- CM5 commands:
  - Opt-in A/B: `scripts/cm5-one-pass-detector-test.sh --case 'v181_default:' --case 'v181_ordered_overlap:FASTEDGE_DIRECT_LABEL_ORDERED_OVERLAPS=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v181-ordered-overlaps --allow-fail`
  - Baked proof: `scripts/cm5-one-pass-detector-test.sh --case 'v181_baked:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v181-ordered-overlaps-baked --allow-fail`
  - Same deployed binary verify: `scripts/cm5-one-pass-detector-test.sh --case 'v181_baked_verify:' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v181-ordered-overlaps-baked-verify --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v181-ordered-overlaps/20260708T062743Z_e6f8e2257853_43ccada4d09f_64296e9cc036/`
  - `metrics/cm5-fastedge-runs-v181-ordered-overlaps-baked/20260708T063008Z_e6f8e2257853_0b5914101891_abb03f6e6314/`
  - `metrics/cm5-fastedge-runs-v181-ordered-overlaps-baked-verify/20260708T063052Z_e6f8e2257853_0b5914101891_abb03f6e6314/`
- Result:
  - All runs preserved 1366 detections and `trace_roi_avg=21.936`, `trace_roi_max=43`.
  - Opt-in A/B wall p95:
    - Default: 1.921216 / 2.136279 / 1.820522 ms; mean 1.959339 ms, median 1.921216 ms.
    - Ordered-overlap: 1.738538 / 1.916838 / 1.845061 ms; mean 1.833479 ms, median 1.845061 ms.
  - Opt-in A/B `trace_publish` p95:
    - Default: 0.638432 / 0.722816 / 0.701359 ms; mean 0.687536 ms.
    - Ordered-overlap: 0.609882 / 0.706472 / 0.672387 ms; mean 0.662914 ms.
  - Baked wall p95: 2.123654 / 1.894728 / 2.089698 ms; mean 2.036027 ms.
  - Same deployed binary baked-verify wall p95: 2.038817 / 1.990592 / 2.357106 ms; mean 2.128838 ms.
- Decision:
  - Reject and revert. The same-binary opt-in result was tempting, but the baked and no-build/no-upload proof did not reproduce the improvement.
  - The hypothesis remains useful: overlap scans are structurally redundant on the current emitted row-run shape, but removing the predicate alone is too small/noisy to be a reliable target win.
  - V182 should target bigger row-vector slab work again: emitted run volume or the row-vector slab fill/drain shape, not a micro-branch inside row-label.

## V180 - fill run gaps fragmentation probe

- Status: rejected env probe; no source behavior change.
- Code shape:
  - Test existing `FASTEDGE_DIRECT_FILL_RUN_GAPS=1` with V179 label-op counters enabled.
  - Compare against `FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1` default so row/run/scan counters are visible on both cases.
- Why testing:
  - V179 showed p95 `trace_label_previous_scan_count` and `trace_label_overlap_count` both at 9217.950, close to the p95 emitted row-run count.
  - A cheap pre-run gap fill could reduce row-run fragmentation before labeling if one-pixel internal gaps were common.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v180_default_labelops:FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1' --case 'v180_fill_gaps_labelops:FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1,FASTEDGE_DIRECT_FILL_RUN_GAPS=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v180-fill-gaps-labelops --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v180-fill-gaps-labelops/20260708T062314Z_e6f8e2257853_ed29407b47a7_e4a37e139727/`
- Result:
  - Both cases preserved 1366 detections.
  - The work shape was identical for default and fill-gaps:
    - `cc_run_count` p95 9615.150; max 14187.
    - `trace_pre_filter_run_count` p95 9615.150; max 14187.
    - `trace_post_filter_run_count` p95 9615.150; max 14187.
    - `trace_label_previous_scan_count` p95 9217.950; max 13238.
    - `trace_label_overlap_count` p95 9217.950; max 13238.
  - Countered wall p95:
    - Default: 2.204890 / 1.803628 / 2.097702 ms; mean 2.035407 ms.
    - Fill-gaps: 2.173672 / 2.266767 / 2.182321 ms; mean 2.207587 ms.
- Decision:
  - Reject. This did not reduce row-run fragmentation or label scan volume and worsened the countered timing set.
  - The gap-fill helper is wired into the emitter, but the current masks either do not contain the short internal gaps it targets, or pending row-run merge already absorbs them.
  - V181 should target the label scan itself only if it can be proven bigger than a micro-branch; otherwise return to row-vector slab emit/fill shape.

## V179 - row-label operation counters

- Status: kept opt-in diagnostic instrumentation; no default detector behavior change intended.
- Code shape:
  - Add row-label operation counters to `ThresholdActiveCellBandEntryRunLabelReport`, `LabeledRowrunRangeReport`, aruco scratch/timing, and `eidos_detect_image` CSV/work-stats output.
  - New fields:
    - `trace_label_new_count`
    - `trace_label_union_count`
    - `trace_label_find_count`
    - `trace_label_previous_scan_count`
    - `trace_label_overlap_count`
    - `trace_label_bound_update_count`
  - Counters are gated behind `FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1`; default runs still report zeros for the new fields.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v179-label-op-counters/20260708T061908Z_e6f8e2257853_ed29407b47a7_e4a37e139727/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v179_default:' --case 'v179_label_ops:FASTEDGE_DIRECT_LABEL_OP_COUNTERS=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v179-label-op-counters --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Detection-set diff was empty.
  - Default case reported zero for the gated new counters.
  - Label-op diagnostic p95 counters:
    - `trace_label_new_count`: 701.850; max 1738.
    - `trace_label_union_count`: 370.050; max 700.
    - `trace_label_find_count`: 370.050; max 700.
    - `trace_label_previous_scan_count`: 9217.950; max 13238.
    - `trace_label_overlap_count`: 9217.950; max 13238.
    - `trace_label_bound_update_count`: 0.
  - Existing row shape in the same run:
    - `cc_run_count` p95: 9615.150; max 14187.
    - `trace_same_candidate_rows` p95: 426.950; max 560.
    - `trace_same_hit_runs` p95: 635.850; max 1651.
- Decision:
  - Keep as opt-in instrumentation. It gives a useful answer: publish/row-label cost is dominated by previous-row scans/overlaps tracking the emitted run volume, not by union/find calls or bounds updates.
  - V180 should target reducing row-run scan volume or making previous-row overlap scans cheaper; optimizing union/find alone is unlikely to move p95 enough.

## V178 - all-bitset slab routing env probe

- Status: rejected env probe; no source behavior change.
- Code shape:
  - Test existing `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0`.
  - This forces eligible slab bands away from the default small-band row-vector path and into bitset routing.
  - Default fast env remains `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=64`.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v178-all-bitset-routing/20260708T061126Z_e6f8e2257853_3d3a07fa5131_da263a073cc6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v178_default64:' --case 'v178_all_bitset:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v178-all-bitset-routing --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Detection-set diff was empty.
  - `detect_wall` p95 values:
    - default64: 2.059011 / 1.793054 / 1.774847 ms; mean/median 1.875637 / 1.793054 ms.
    - all-bitset: 1.809516 / 1.836839 / 1.924811 ms; mean/median 1.857055 / 1.836839 ms.
  - `internal_total` p95 values:
    - default64: 2.027154 / 1.776416 / 1.760020 ms; mean/median 1.854530 / 1.776416 ms.
    - all-bitset: 1.793801 / 1.819836 / 1.908941 ms; mean/median 1.840859 / 1.819836 ms.
  - `emit_trace_cc_runs` p95 values:
    - default64: 1.196250 / 0.905755 / 1.016547 ms; mean/median 1.039517 / 1.016547 ms.
    - all-bitset: 0.934061 / 0.911923 / 1.024799 ms; mean/median 0.956928 / 0.934061 ms.
  - `trace_publish` p95 values:
    - default64: 0.814761 / 0.622968 / 0.653106 ms; mean/median 0.696945 / 0.653106 ms.
    - all-bitset: 0.607994 / 0.603032 / 0.687915 ms; mean/median 0.632980 / 0.607994 ms.
  - `decode_post` p95 was higher for all-bitset in all three repeats:
    - default64: 0.283873 / 0.294945 / 0.289896 ms.
    - all-bitset: 0.298071 / 0.315539 / 0.302882 ms.
- Decision:
  - Reject as a default. All-bitset improves the targeted emit/publish means but does not improve the actual wall p95 requirement cleanly: it loses wall p95 in two of three paired repeats and worsens wall/internal median.
  - This does confirm that routing can reduce `emit_trace_cc_runs`; the missing piece is downstream shape/timing interaction, not simply "bitset is always faster."
  - Future work should either isolate why all-bitset raises decode/post timing despite identical detection sets, or use more selective routing than `0`.

## V177 - persistent root-run relabel scratch probe

- Status: rejected code probe; code reverted after same-binary CM5 A/B.
- Code shape:
  - Add `trace_two_range_fast_bounds_root_run_relabel_bottom_drain` to `crates/aruco/src/roi_frontend_env.rs::Scratch`.
  - In `candidate_geom_after_bounds`, replace the local `TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanScratch::default()` with the persistent scratch field.
  - Add temporary env fallback `FASTEDGE_DIRECT_ROOT_RUN_RELABEL_LOCAL_SCRATCH=1` so the same binary could compare persistent scratch against the old local scratch behavior.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v177-rootrun-scratch/20260708T060849Z_e6f8e2257853_df992f9c5cbb_f8c67a291214/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v177_persistent:' --case 'v177_local:FASTEDGE_DIRECT_ROOT_RUN_RELABEL_LOCAL_SCRATCH=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v177-rootrun-scratch --allow-fail`
- Result:
  - All cases preserved 1366 detections.
  - Detection-set diff was empty.
  - Persistent scratch wall p95 values: 2.073476 / 1.981233 / 2.236524 ms; mean 2.097078 ms.
  - Old local scratch wall p95 values: 1.766106 / 1.780282 / 1.860776 ms; mean 1.802388 ms.
  - Persistent scratch internal p95 mean: 2.075598 ms.
  - Old local scratch internal p95 mean: 1.783389 ms.
  - Persistent `trace_publish` p95 mean: 0.759952 ms.
  - Old local scratch `trace_publish` p95 mean: 0.612222 ms.
- Decision:
  - Reject. The same-binary A/B shows the old local scratch path is faster on all repeats.
  - Revert the persistent scratch field and env toggle.
  - Do not assume scratch reuse is a free win in this path. The next publish-side work should be diagnostic sub-timers or row-label counters, not persistence of this scratch.

## V176 - edge-mask 16-bit run expansion probe

- Status: rejected code probe; code reverted after baked CM5 proof.
- Code shape:
  - Start from V172/V175 reverted diagnostic baseline.
  - Add env gate `FASTEDGE_DIRECT_MASK16_EDGE_RUNS=1`.
  - For the common single 16-wide vector slab path, replace repeated `trailing_zeros`/`trailing_ones` run extraction with start/end edge masks:
    - `starts = masked & !(masked << 1)`
    - `ends = masked & !(masked >> 1)`
  - The goal was to reduce mixed-mask run expansion overhead without changing emitted spans.
- CM5 artifacts:
  - Opt-in A/B: `metrics/cm5-fastedge-runs-v176-mask16-edge-runs/20260708T060157Z_e6f8e2257853_c4bb7967f8a2_06adbc1297f1/`
  - Baked/off proof: `metrics/cm5-fastedge-runs-v176-mask16-edge-runs-baked/20260708T060339Z_e6f8e2257853_8da3ea7fdf5d_b7f3d9e54a36/`
- Command shapes:
  - Opt-in: `scripts/cm5-one-pass-detector-test.sh --case 'v176_default:' --case 'v176_edge_runs:FASTEDGE_DIRECT_MASK16_EDGE_RUNS=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v176-mask16-edge-runs --allow-fail`
  - Baked/off: `scripts/cm5-one-pass-detector-test.sh --case 'v176_baked:' --case 'v176_edge_off:FASTEDGE_DIRECT_MASK16_EDGE_RUNS=0' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v176-mask16-edge-runs-baked --allow-fail`
- Result:
  - All cases preserved 1366 detections.
  - Detection-set diff was empty for opt-in and baked/off.
  - Opt-in A/B looked promising:
    - default wall p95 values: 1.795071 / 1.766294 / 1.779452 ms; mean 1.780272 ms.
    - edge wall p95 values: 1.719915 / 1.794710 / 1.725519 ms; mean 1.746715 ms.
    - default internal p95 mean: 1.765666 ms.
    - edge internal p95 mean: 1.732864 ms.
    - default `emit_trace_cc_runs` p95 values: 0.958841 / 0.952348 / 0.930852 ms.
    - edge `emit_trace_cc_runs` p95 values: 0.896050 / 0.901763 / 0.928826 ms.
  - Baked proof failed:
    - baked wall p95 values: 1.974329 / 1.834307 / 2.108315 ms; mean 1.972317 ms.
    - edge-off wall p95 values: 1.876224 / 1.961977 / 1.788375 ms; mean 1.875525 ms.
    - baked internal p95 mean: 1.923347 ms.
    - edge-off internal p95 mean: 1.853530 ms.
- Decision:
  - Reject. The opt-in run improved emit/wall mean, but baked default was slower than explicit off on the real wall/internal p95 requirement.
  - Revert `FASTEDGE_DIRECT_MASK16_EDGE_RUNS` code and default.
  - Next V177 should move to a structural issue surfaced by the explorers: either relabel scratch reuse/diagnostics or backend routing/support-filter vector slab shape, not another tiny single16 expansion variant.

## V175 - packed pending row-vector slab probe

- Status: rejected code probe; code reverted after baked CM5 proof.
- Code shape:
  - Start from V172/V174 current diagnostic baseline.
  - Add env gate `FASTEDGE_DIRECT_SLAB_PACKED_PENDING=1`.
  - Replace row-vector slab pending state `Vec<Option<(usize, usize)>>` with a packed `PendingComponentRun { x0: u32, x1: u32 }` sentinel path inside `emit_threshold_active_cell_slab_run_entries`.
  - The goal was to reduce per-row pending-run state overhead in the row-vector slab path that V172 identified as the dominant p95 emitted-row tail.
- CM5 artifacts:
  - Opt-in A/B: `metrics/cm5-fastedge-runs-v175-packed-pending/20260708T013736Z_e6f8e2257853_d8e475898d28_9100dccb95d4/`
  - Baked/off proof: `metrics/cm5-fastedge-runs-v175-packed-pending-baked/20260708T013922Z_e6f8e2257853_990a8b616fb5_cce2dd2d3862/`
- Command shapes:
  - Opt-in: `scripts/cm5-one-pass-detector-test.sh --case 'v175_default:' --case 'v175_packed_pending:FASTEDGE_DIRECT_SLAB_PACKED_PENDING=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v175-packed-pending --allow-fail`
  - Baked/off: `scripts/cm5-one-pass-detector-test.sh --case 'v175_baked:' --case 'v175_packed_off:FASTEDGE_DIRECT_SLAB_PACKED_PENDING=0' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v175-packed-pending-baked --allow-fail`
- Result:
  - All cases preserved 1366 detections.
  - Detection-set diff was empty for all baked/off repeats.
  - Opt-in A/B was mixed:
    - default wall p95 mean/median: 1.891357 / 1.791260 ms.
    - packed wall p95 mean/median: 1.797504 / 1.811065 ms.
    - default `emit_trace_cc_runs` p95 mean/median: 0.995428 / 0.948015 ms.
    - packed `emit_trace_cc_runs` p95 mean/median: 0.940015 / 0.939377 ms.
  - Baked proof failed:
    - baked wall p95 values: 1.853219 / 1.889131 / 1.816336 ms; mean/median 1.852895 / 1.853219 ms.
    - packed-off wall p95 values: 1.803818 / 1.890551 / 1.768866 ms; mean/median 1.821078 / 1.803818 ms.
    - baked internal p95 mean/median: 1.836678 / 1.838342 ms.
    - packed-off internal p95 mean/median: 1.806264 / 1.787436 ms.
- Decision:
  - Reject. The opt-in run hinted at lower emit mean, but baked default was slower than packed-off on wall and internal p95 while preserving identical detections.
  - Revert all `FASTEDGE_DIRECT_SLAB_PACKED_PENDING` code. Keep V172 backend attribution counters.
  - Next V176 should not target pending-state representation alone. V172/V173 still point at row-vector slab control/loop shape and emitted row-run tail.

## V174 - mid hybrid cutoff sweep after backend attribution

- Status: rejected env probe.
- Code shape:
  - No source behavior change.
  - Tests existing `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` values 40, 48, and 56 against default 64.
  - Why this was worth retesting: V172 showed the p95 emitted-row tail is in row-vector slab work, not bitset slab work. V127 tested cutoff 32 and it was too aggressive/unstable; V174 tests narrower movement of only higher-active vector bands into bitset.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v174-hybrid-cutoff-mid-sweep/20260708T012933Z_e6f8e2257853_3d3a07fa5131_da263a073cc6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v174_default64:' --case 'v174_hybrid40:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=40' --case 'v174_hybrid48:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=48' --case 'v174_hybrid56:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=56' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v174-hybrid-cutoff-mid-sweep --allow-fail`
- Result:
  - All cases preserved 1366 detections.
  - Detection-set diff was empty for every case.
  - `detect_wall` p95 mean/median:
    - default64: 1.824109 / 1.829042 ms.
    - hybrid40: 1.956712 / 1.851256 ms.
    - hybrid48: 1.849219 / 1.769174 ms.
    - hybrid56: 1.979910 / 1.959362 ms.
  - `emit_trace_cc_runs` p95 mean/median:
    - default64: 0.968165 / 0.987172 ms.
    - hybrid40: 1.089981 / 0.974824 ms.
    - hybrid48: 0.973969 / 0.938491 ms.
    - hybrid56: 1.108923 / 1.025198 ms.
  - `trace_publish` p95 mean/median:
    - default64: 0.654341 / 0.637389 ms.
    - hybrid40: 0.790680 / 0.738750 ms.
    - hybrid48: 0.645323 / 0.592443 ms.
    - hybrid56: 0.750202 / 0.735518 ms.
- Decision:
  - Reject. Hybrid48 has a cleaner median and slightly lower `trace_publish`, but repeat 3 regressed wall and emit enough that it does not beat default64 on the actual three-run p95 requirement.
  - Keep default 64. V175 should not be another static hybrid cutoff. The next useful row-vector slab probe needs a different mechanism.

## V173 - row-vector slab fill detail profile

- Status: diagnostic complete; no source behavior change beyond V172 instrumentation.
- Code shape:
  - Runs current V172 with existing intrusive detail timers enabled:
    - `FASTEDGE_DIRECT_PROFILE=1`
    - `FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1`
    - `FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1`
    - `FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1`
  - Purpose: split row-vector slab publish work into bit-read, run-push, profile, scan, and unaccounted buckets before choosing the next optimization.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v173-vec-detail-profile/20260708T012757Z_e6f8e2257853_3d3a07fa5131_da263a073cc6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v173_vec_detail_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v173-vec-detail-profile --allow-fail`
- Result:
  - Preserved 1366 detections with empty detection-set diff.
  - Headline timing is intentionally not representative because per-operation timers are intrusive: `detect_wall` p95 5.815614 ms.
  - Detail p95s:
    - `trace_publish_row_emit`: 3.655638 ms.
    - `trace_slab_cell_fill`: 3.593650 ms.
    - `trace_slab_bit_read`: 0.509483 ms.
    - `trace_slab_run_push`: 0.464362 ms.
    - `trace_slab_profile`: 0.555602 ms.
    - `trace_slab_cell_fill_unaccounted`: 1.928471 ms.
    - `trace_slab_scan`: 0.038013 ms.
- Decision:
  - Treat as attribution only.
  - The measured row-vector cost is not explained by one tiny helper. Even under intrusive timing, bit-read and run-push are each smaller than loop/control/unaccounted work.
  - This supports a structural V175 target in `emit_threshold_active_cell_slab_run_entries`, but V174 showed static hybrid cutoff is not enough.

## V172 - row-emitter backend attribution profile

- Status: diagnostic complete; instrumentation kept.
- Code shape:
  - Adds profile-only counters to `ThresholdActiveCellBandRunEmitProfile`:
    - `slab_vec_bands`, `slab_vec_active_cells`, `slab_vec_row_runs`
    - `slab_bitset_bands`, `slab_bitset_active_cells`, `slab_bitset_row_runs`
  - Exports those counters through `examples/eidos-detectors/detect_image.rs` per-frame records and work-stat summaries.
  - No detector behavior change is intended; counters are populated only through the existing profile path.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v172-backend-profile/20260708T012511Z_e6f8e2257853_3d3a07fa5131_da263a073cc6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v172_backend_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v172-backend-profile --allow-fail`
- Result:
  - Preserved 1366 detections with empty detection-set diff.
  - Profiled headline p95: `detect_wall` 1.872440 ms, `internal_total` 1.858543 ms, `mask_prep` 0.388441 ms, `emit_trace_cc_runs` 1.017194 ms, `trace_publish` 0.689817 ms, `decode_post` 0.288514 ms.
  - Backend work-stat p95s:
    - `trace_emit_slab_vec_bands`: 55.150; max 60.
    - `trace_emit_slab_vec_active_cells`: 1938.600; max 2390.
    - `trace_emit_slab_vec_row_runs`: 9292.200; max 14187.
    - `trace_emit_slab_bitset_bands`: 0.450; max 10.
    - `trace_emit_slab_bitset_active_cells`: 31.050; max 689.
    - `trace_emit_slab_bitset_row_runs`: 116.550; max 3211.
  - Hot-frame profile examples:
    - `j2`: `trace_publish` 864.648 us, `trace_publish_row_emit` 573.497 us, `trace_publish_row_label` 150.836 us, 14187 emitted row runs.
    - `cap001`: `trace_publish` 679.444 us, `trace_publish_row_emit` 487.757 us, `trace_publish_row_label` 112.314 us, 13610 emitted row runs.
    - `j3`: `trace_publish` 727.500 us, `trace_publish_row_emit` 501.886 us, `trace_publish_row_label` 115.149 us, 10466 emitted row runs.
- Decision:
  - Keep the counters; they are low-risk profile instrumentation and directly answer which backend owns the row-run tail.
  - The p95 emitted-run tail is overwhelmingly row-vector slab work, not bitset slab work. Future V175+ work should target `emit_threshold_active_cell_slab_run_entries`, especially mixed 16-bit run expansion and row-vector push/drain behavior. Bitset micro-specialization is the wrong area unless a later routing change moves substantial work there.

## V171 - slab bitset direct OR16 helper probe

- Status: rejected code probe; code reverted.
- Code shape:
  - Added opt-in `FASTEDGE_DIRECT_SLAB_OR16_FAST=1` for the slab-bitset single-16 active-cell path.
  - The probe wrote a 16-bit mask directly into the slab row word(s) with a specialized helper instead of calling the generic `or_slab_bits(row_words, x0, bits, 16)`.
  - After the opt-in A/B looked mildly positive, it was briefly baked default-on with `FASTEDGE_DIRECT_SLAB_OR16_FAST=0` as the off switch for the required proof run.
- CM5 artifacts:
  - Opt-in A/B: `metrics/cm5-fastedge-runs-v171-or16-fast/20260708T010955Z_e6f8e2257853_3d9bbc28cb9f_5d0690d44c0f/`
  - Baked-vs-off proof: `metrics/cm5-fastedge-runs-v171-or16-baked/20260708T011315Z_e6f8e2257853_7d21401c5707_719068b7b820/`
- Command shapes:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v171_default:' --case 'v171_or16_fast:FASTEDGE_DIRECT_SLAB_OR16_FAST=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v171-or16-fast --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v171_baked:' --case 'v171_or16_off:FASTEDGE_DIRECT_SLAB_OR16_FAST=0' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v171-or16-baked --allow-fail`
- Result:
  - All V171 runs preserved 1366 detections with empty detection-set diffs.
  - Opt-in A/B looked positive over three repeats:
    - Default `detect_wall` p95s: 1.778685, 1.769555, 1.776433 ms.
    - OR16-fast `detect_wall` p95s: 1.760972, 1.747272, 1.733518 ms.
    - Default `emit_trace_cc_runs` mean/median p95: 0.936813 / 0.937577 ms.
    - OR16-fast `emit_trace_cc_runs` mean/median p95: 0.910651 / 0.906466 ms.
  - Baked proof contradicted the opt-in result:
    - Baked `detect_wall` p95s: 1.864087, 1.858077, 1.998553 ms; mean/median 1.906906 / 1.864087 ms.
    - OR16-off `detect_wall` p95s: 1.789330, 1.940274, 1.760707 ms; mean/median 1.830104 / 1.789330 ms.
    - Baked `emit_trace_cc_runs` mean/median p95: 1.049036 / 1.050987 ms.
    - OR16-off `emit_trace_cc_runs` mean/median p95: 0.971554 / 0.959567 ms.
    - Baked `trace_publish` mean/median p95: 0.707061 / 0.709626 ms.
    - OR16-off `trace_publish` mean/median p95: 0.657674 / 0.672162 ms.
- Decision:
  - Reject and revert. The direct OR16 helper preserved outputs but made the baked default slower in both wall and the targeted CC/emission bucket.
  - Lesson: small specialized write helpers in the single16 slab path are not currently reliable levers. Continue attacking work shape and stage boundaries instead of micro-specializing this store.

## V170 - slab bitset absolute 16-wide read probe

- Status: rejected code probe; code reverted.
- Code shape:
  - Added opt-in `FASTEDGE_DIRECT_SLAB_ABS16_READ=1` for the slab-bitset single-16 active-cell path.
  - The probe read the 16 pixels from an absolute frame offset instead of constructing a row slice and passing `x0` to the existing prechecked NEON reader.
  - After the opt-in A/B looked mildly positive in the targeted bucket, the probe was briefly baked default-on with `FASTEDGE_DIRECT_SLAB_ABS16_READ=0` as an off switch for a proof run.
- CM5 artifacts:
  - Opt-in A/B: `metrics/cm5-fastedge-runs-v170-abs16-read/20260708T010113Z_e6f8e2257853_19036b8916f5_9d1c345f1129/`
  - Opt-in recheck: `metrics/cm5-fastedge-runs-v170-abs16-read-recheck/20260708T010156Z_e6f8e2257853_19036b8916f5_9d1c345f1129/`
  - Baked-vs-off proof: `metrics/cm5-fastedge-runs-v170-abs16-baked/20260708T010429Z_e6f8e2257853_91f731fdfedf_e1f43e1308c0/`
- Command shapes:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v170_default:' --case 'v170_abs16_read:FASTEDGE_DIRECT_SLAB_ABS16_READ=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v170-abs16-read --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v170_default_recheck:' --case 'v170_abs16_read_recheck:FASTEDGE_DIRECT_SLAB_ABS16_READ=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v170-abs16-read-recheck --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v170_baked:' --case 'v170_abs16_off:FASTEDGE_DIRECT_SLAB_ABS16_READ=0' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v170-abs16-baked --allow-fail`
- Result:
  - All V170 runs preserved 1366 detections with empty detection-set diffs.
  - Opt-in plus recheck, six repeats combined, looked promising in the target bucket: default `emit_trace_cc_runs` mean/median p95 1.092562 / 1.072144 ms; abs16-read mean/median p95 1.013775 / 0.998364 ms.
  - The required baked proof contradicted that: baked `detect_wall` mean/median p95 1.893658 / 1.879991 ms; off mean/median p95 1.788068 / 1.797713 ms.
  - The baked proof also lost the targeted bucket: baked `emit_trace_cc_runs` mean/median p95 0.989913 / 0.991768 ms; off mean/median p95 0.940476 / 0.939952 ms.
- Decision:
  - Reject and revert. The opt-in result was not reliable enough; when tested as the actual default against an off switch, both wall and `emit_trace_cc_runs` were worse.
  - Lesson: avoiding the row-slice construction in the single16 slab path is not a real lever on CM5. Continue targeting row-emitter cell-fill/mixed-mask work, but do not revisit this absolute-read helper.

## V169 - row-stage profile refresh and range-label A/B

- Status: diagnostic complete; range-label env probe rejected.
- Code shape:
  - No source behavior was changed for the profile refresh.
  - Env-only A/B tested the existing `FASTEDGE_DIRECT_LABEL_RANGE_APPLY=1` path, which calls the in-place row labeler with explicit current/previous row ranges instead of deriving those ranges from row offsets inside the labeler.
- CM5 artifacts:
  - Profile refresh: `metrics/cm5-fastedge-runs-v169-emit-profile-refresh/20260708T005701Z_e6f8e2257853_04143ec63568_688341d44130/`
  - Range-label A/B: `metrics/cm5-fastedge-runs-v169-range-label-ab/20260708T005745Z_e6f8e2257853_04143ec63568_688341d44130/`
- Command shapes:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v169_emit_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v169-emit-profile-refresh --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v169_default:' --case 'v169_range_label:FASTEDGE_DIRECT_LABEL_RANGE_APPLY=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v169-range-label-ab --allow-fail`
- Profile result:
  - Preserved 1366 detections.
  - Key p95s: `detect_wall` 1.863424 ms, `mask_prep` 0.399092 ms, `emit_trace_cc_runs` 1.054494 ms, `trace_publish` 0.719339 ms, `trace_publish_row_emit` 0.442089 ms, `trace_publish_row_label` 0.098900 ms, `trace_slab_cell_fill` 0.402545 ms, `trace_slab_scan` 0.039534 ms, `trace_relabel` 0.179077 ms, `decode_post` 0.296489 ms.
  - Row work shape: `trace_emit_single_bitmask16_rows` p95 15088.8, `trace_emit_grouped_mask_rows` p95 7488.8, `trace_emit_raw_mixed_masks` p95 12488.85, `trace_emit_row_runs` p95 9615.15.
- Range-label A/B result:
  - All six cases preserved 1366 detections with empty detection-set diffs.
  - Default `detect_wall` p95s: 1.705560, 1.842374, 1.792938 ms; range-label p95s: 1.745434, 1.789494, 1.809259 ms.
  - Default `emit_trace_cc_runs` p95s: 0.902326, 0.987952, 0.903175 ms; range-label p95s: 0.910642, 1.045034, 0.943620 ms.
  - Default `trace_relabel` p95 mean was 0.182199 ms; range-label mean was 0.177520 ms, so the local label substep may be slightly cheaper but it did not survive as an end-to-end win.
- Decision:
  - Reject defaulting `FASTEDGE_DIRECT_LABEL_RANGE_APPLY=1`. It preserved outputs but worsened `emit_trace_cc_runs` p95 on average and did not move wall p95.
  - V170 should target row-emitter cell fill / mixed partial-cell production, not row-label range addressing. V169 reinforced that scan and row-label are smaller than the `trace_slab_cell_fill` / `trace_publish_row_emit` bucket.

## V168 - exact point pregate fixed sort network

- Status: rejected code probe; code reverted.
- Code shape:
  - Adds opt-in env gate `EIDOS_PREDECODE_EXACT_SORT_NETWORK=1`.
  - When enabled, the exact AprilTag16h5 point pregate sorts its 16 payload samples with a fixed bitonic compare-swap network instead of the current insertion sort.
  - The threshold/key semantics are intended to stay identical; this only changes the 16-value sorting kernel used before walking threshold keys.
  - Default behavior is unchanged when the env is unset.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v168-exact-sort-network/20260708T005101Z_e6f8e2257853_508fb114cd31_45439ee7858a/`
- Command shape:
  - Planned: `scripts/cm5-one-pass-detector-test.sh --case 'v168_default:' --case 'v168_sort_network:EIDOS_PREDECODE_EXACT_SORT_NETWORK=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v168-exact-sort-network --allow-fail`
- Result:
  - Both cases preserved 1366 detections with an empty detection-set diff.
  - `v168_default`: `detect_wall` p95 2.032255 ms, `emit_trace_cc_runs` p95 1.127874 ms, `decode_post` p95 0.288058 ms, `failed_local_split_build` p95 0.115176 ms.
  - `v168_sort_network`: `detect_wall` p95 1.746079 ms, `emit_trace_cc_runs` p95 0.950712 ms, `decode_post` p95 0.326810 ms, `failed_local_split_build` p95 0.157237 ms.
  - Decode pass totals and split work shape were unchanged.
- Decision:
  - Reject and revert. The wall p95 improvement came from the default case hitting a CC/emission outlier (`c3` trace 4.319556 ms), not from the targeted decode change.
  - The target bucket worsened: fixed-network exact point sorting increased `failed_local_split_build` p95 and `decode_post` p95.
  - The current insertion-sort exact point kernel remains better on CM5 for this workload.

## V167 - failed-local split pregate outcome counters

- Status: diagnostic instrumentation; code reverted after artifact capture.
- Code shape:
  - Extends failed-local split pregate accounting with reject reason counters:
    - `failed_local_split_pregate_invalid_reject_count`
    - `failed_local_split_pregate_range_reject_count`
    - `failed_local_split_pregate_point_reject_count`
    - `failed_local_split_pregate_delta_reject_count`
  - Uses the existing `PredecodeGridPregateOutcome` from the same pregate function, so accepted/rejected behavior is intended to be unchanged.
  - Exports the counters through detector timing records and `work_stats.csv`.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v167-pregate-outcomes/20260708T004548Z_e6f8e2257853_652427994b23_a364d16fb9e9/`
- Command shape:
  - Planned: `scripts/cm5-one-pass-detector-test.sh --case 'v167_pregate_outcomes:' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v167-pregate-outcomes --allow-fail`
- Result:
  - Preserved 1366 detections.
  - `detect_wall` p95 1.919141 ms, `emit_trace_cc_runs` p95 1.059779 ms, `decode_post` p95 0.297489 ms, `failed_local_split_build` p95 0.113524 ms.
  - Split pregate work distribution:
    - attempts avg/p95/max: 72.513 / 215.300 / 262.
    - rejects avg/p95/max: 71.590 / 213.600 / 261.
    - range rejects avg/p95/max: 13.231 / 50.000 / 71.
    - point rejects avg/p95/max: 58.256 / 149.400 / 219.
    - delta rejects avg/p95/max: 0.103 / 1.000 / 2.
    - invalid rejects were zero.
    - accepts avg/p95/max: 0.923 / 5.000 / 10.
- Decision:
  - Diagnostic complete; code reverted to avoid carrying hot-path counter overhead.
  - V166/V167 together show delta is not the lever. The failed-local split cost is dominated by exact point pregate rejects, so V168 should target either cheaper exact point evaluation or fewer generated candidates before point pregate, while preserving all split families.

## V166 - failed-local pregate delta-first probe

- Status: rejected code probe; code reverted.
- Code shape:
  - Adds opt-in env gate `EIDOS_PREDECODE_GRID_PREGATE_DELTA_FIRST=1`.
  - When enabled, `predecode_quad_grid_pregate_outcome` checks the existing border-delta condition before the exact dictionary point pregate.
  - The accepted/rejected condition set is intended to stay identical; only the order changes so candidates that fail border contrast can avoid the exact point-sort/dictionary work.
  - Default behavior is unchanged when the env is unset.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v166-delta-first-pregate/20260708T003928Z_e6f8e2257853_47dd8a93b45a_5e9d13816df9/`
- Command shape:
  - Planned: `scripts/cm5-one-pass-detector-test.sh --case 'v166_default:' --case 'v166_delta_first:EIDOS_PREDECODE_GRID_PREGATE_DELTA_FIRST=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v166-delta-first-pregate --allow-fail`
- Result:
  - Both cases preserved 1366 detections and the same failed-local work shape.
  - `v166_default`: `detect_wall` p95 1.875412 ms, `emit_trace_cc_runs` p95 1.060828 ms, `decode_post` p95 0.287741 ms, `failed_local_split_build` p95 0.117259 ms, `failed_local_decode` p95 0.011528 ms.
  - `v166_delta_first`: `detect_wall` p95 1.891471 ms, `emit_trace_cc_runs` p95 0.940982 ms, `decode_post` p95 0.309103 ms, `failed_local_split_build` p95 0.124336 ms, `failed_local_decode` p95 0.012807 ms.
  - Decode pass totals were identical in shape: base 1971 input / 1353 decoded / 1353 added, failed-local 96 input / 71 decoded / 57 added.
- Decision:
  - Reject and revert. Delta-first preserved detections but made decode p95 worse, which means many common rejected split candidates are cheaper to reject by exact point gate than by paying border sampling first.
  - Lesson: keep point-first ordering; the next failed-local optimization needs to reduce generated split attempts or make exact point pregate cheaper, not reorder delta before point.

## V165 - ROI-derived active-cell scope for cached-grid publisher

- Status: rejected code probe; code reverted.
- Code shape:
  - Adds opt-in env gate `FASTEDGE_DIRECT_ROI_ACTIVE_SCOPE_CELLS=1`.
  - When the direct trace ROI coverage gate would fall back to full-frame, build `trace_sparse_active_cells` from padded trace ROI boxes and feed that active-cell mask through the existing direct labeled-rowrun `cell_keep` hook.
  - Avoids the V147 row-span exact-run publisher and keeps the known-good direct labeled-rowrun path.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v165-roi-active-scope/20260708T002805Z_e6f8e2257853_33de2893a8a4_540b97891c4a/`
- Command shape:
  - Initial A/B: `scripts/cm5-one-pass-detector-test.sh --case 'v165_default:' --case 'v165_roi_active_scope:FASTEDGE_DIRECT_ROI_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_LEAN_CELL_KEEP=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v165-roi-active-scope --allow-fail`
- Result:
  - Both cases preserved 1366 detections; detection-set diff was empty.
  - Default `detect_wall` p95 1.753693 ms, `emit_trace_cc_runs` p95 0.906965 ms, `trace_publish` p95 0.595402 ms.
  - V165 `detect_wall` p95 1.798080 ms, `emit_trace_cc_runs` p95 0.931899 ms, `trace_publish` p95 0.621516 ms.
  - V165 did mark `trace_roi_scope_used` for all 78 frames, but it did not reduce the actual work shape: `direct_active_cells` avg/p95 stayed 1045.628 / 2070.450, `cc_run_count` stayed 5285.846 / 9615.150, `cc_label_count` stayed 303.564 / 701.850, and `trace_pre_filter_run_count` / `trace_post_filter_run_count` stayed 5285.846 / 9615.150.
- Decision:
  - Reject and revert. Feeding ROI boxes through `cell_keep` as implemented did not reduce active cells or CC runs, so it only added overhead.
  - Lesson: the trace ROIs being generated at this point cover the same active-cell support that the direct publisher already visits after padding. The next useful work needs either better/smaller ROI construction before this point or a direct attack on run production/labeling, not another post-hoc ROI cell mask.

## V164 - direct trace ROI union-gate diagnostic

- Status: diagnostic.
- Code shape:
  - No code change.
  - Env-only test of `FASTEDGE_DIRECT_TRACE_ROI_UNION_GATE=1` against current default.
  - Purpose: determine whether the existing ROI rowrun label cleaner is viable when the coverage gate uses union area instead of summed area, before writing a new ROI-derived active-cell scope path.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v164-roi-union-gate/20260708T002301Z_e6f8e2257853_04143ec63568_688341d44130/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v164_default:' --case 'v164_union_gate:FASTEDGE_DIRECT_TRACE_ROI_UNION_GATE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v164-roi-union-gate --allow-fail`
- Result:
  - Both cases preserved 1366 detections; detection-set diff was empty.
  - Default `detect_wall` p95 1.786407 ms, `emit_trace_cc_runs` p95 0.958021 ms, `trace_publish` p95 0.637408 ms.
  - Union gate `detect_wall` p95 1.753903 ms, `emit_trace_cc_runs` p95 0.933760 ms, `trace_publish` p95 0.609180 ms.
  - But work counters showed no actual scope change: both cases had `trace_roi_scope_used` avg/p95 0, `trace_roi_scope_full_frame` avg/p95 1, `direct_active_cells` avg 1045.628 / p95 2070.450, and `cc_run_count` avg 5285.846 / p95 9615.150.
- Decision:
  - Completed diagnostic; do not treat the small timing delta as a real improvement.
  - Existing union gate did not cause the ROI path to be used on this run. V165 should implement explicit ROI-derived active cells for the normal cached-grid publisher.

## V163 - current active-scope cell diagnostic

- Status: diagnostic.
- Code shape:
  - No detector behavior change by default.
  - Env-only retest of `FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1` on the current reverted baseline, with row-stage and emit-detail profiling.
  - Compares default full-frame scoped publish against sparse active-cell scope, because V161/V162 show small reader-level changes do not materially reduce `cc_run_count`; a larger active-cell reduction is needed, but V147 row spans exploded run/label shape.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v163-active-scope-profile/20260708T002111Z_e6f8e2257853_04143ec63568_688341d44130/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v163_profile_default:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --case 'v163_active_scope:FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --case 'v163_active_scope_pad1:FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS_PAD=1,FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v163-active-scope-profile --allow-fail`
- Result:
  - All three cases preserved 1366 detections.
  - Profiled default `detect_wall` p95 1.999632 ms, `emit_trace_cc_runs` p95 1.165337 ms, `trace_publish` p95 0.744849 ms.
  - `FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1`: `detect_wall` p95 1.980331 ms, `emit_trace_cc_runs` p95 1.171352 ms, `trace_publish` p95 0.735627 ms.
  - `FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1,FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS_PAD=1`: `detect_wall` p95 1.903029 ms, `emit_trace_cc_runs` p95 1.056901 ms, `trace_publish` p95 0.745671 ms.
  - Work counters were effectively identical across all three cases: `direct_active_cells` avg 1045.628 / p95 2070.450, `direct_partial_active_cells` avg 954.487 / p95 1951.050, `cc_run_count` avg 5285.846 / p95 9615.150, `trace_emit_single_bitmask16_rows` avg 8139.077 / p95 15088.800, `trace_emit_row_runs` avg 5285.846 / p95 9615.150.
  - ROI scope counters also stayed full-frame: `trace_roi_scope_used` avg/p95 0, `trace_roi_scope_full_frame` avg/p95 1.
- Decision:
  - Completed diagnostic; do not promote active-scope env as-is.
  - This path does not provide ROI scoping. It rebuilds essentially the same active-cell set that the normal publisher already emits, so it cannot reduce `cc_run_count`.
  - V164 should test a different shape: derive active cells from trace ROI boxes and feed those cells into the normal cached-grid publisher, avoiding the V147 row-span exact-run explosion while actually reducing active cell coverage.

## V162 - mixed-cutoff adjacent 16-wide slab-bitset grouping

- Status: rejected code probe; code reverted.
- Code shape:
  - Added opt-in env gate `FASTEDGE_DIRECT_SLAB_BITSET_MIXED16_GROUP=1`.
  - In the slab-bitset emitter only, when adjacent partial cells are contiguous 16-wide spans but do not qualify for the existing same-cutoff group, group up to four of them into one <=64-bit read.
  - Extended the grouped active-cell bit reader with a NEON path for all-16-wide grouped cells with per-cell cutoffs.
  - Intended emitted mask was identical to the previous per-cell single16 path.
- CM5 artifact:
  - Initial one-run A/B: `metrics/cm5-fastedge-runs-v162-mixed16-group/20260708T001627Z_e6f8e2257853_2606853e31ca_1f5f557a2126/`
  - Paired 3-run verify: `metrics/cm5-fastedge-runs-v162-mixed16-group-paired3/20260708T001656Z_e6f8e2257853_2606853e31ca_1f5f557a2126/`
  - Profiled A/B: `metrics/cm5-fastedge-runs-v162-mixed16-group-profile/20260708T001733Z_e6f8e2257853_2606853e31ca_1f5f557a2126/`
- Command shape:
  - Initial: `scripts/cm5-one-pass-detector-test.sh --case 'v162_default:' --case 'v162_mixed16_group:FASTEDGE_DIRECT_SLAB_BITSET_MIXED16_GROUP=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v162-mixed16-group --allow-fail`
  - Paired verify: `scripts/cm5-one-pass-detector-test.sh --case 'v162_default:' --case 'v162_mixed16_group:FASTEDGE_DIRECT_SLAB_BITSET_MIXED16_GROUP=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v162-mixed16-group-paired3 --allow-fail`
  - Profile: `scripts/cm5-one-pass-detector-test.sh --case 'v162_profile_default:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --case 'v162_profile_mixed16_group:FASTEDGE_DIRECT_SLAB_BITSET_MIXED16_GROUP=1,FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v162-mixed16-group-profile --allow-fail`
- Result:
  - All runs preserved 1366 detections; detection-set diffs were empty.
  - Initial one-run A/B looked promising: default `detect_wall` p95 2.131269 ms, V162 1.763060 ms; default `emit_trace_cc_runs` p95 1.280549 ms, V162 1.030965 ms.
  - Paired 3-run did not confirm:
    - Default `detect_wall` p95s: 1.787045 ms, 1.905243 ms, 1.769779 ms.
    - V162 `detect_wall` p95s: 1.978946 ms, 1.781019 ms, 2.406425 ms.
    - Default `emit_trace_cc_runs` p95s: 1.044504 ms, 1.036067 ms, 0.927576 ms.
    - V162 `emit_trace_cc_runs` p95s: 1.037070 ms, 0.938250 ms, 1.388577 ms.
  - Profiled counters showed the reason it was not enough: average `trace_emit_single_bitmask16_rows` only moved 8139.077 -> 8051.897, `trace_emit_grouped_mask_rows` 3374.359 -> 3381.333, `trace_emit_single16_mixed_masks` 4818.410 -> 4782.705, and `cc_run_count` stayed exactly unchanged at avg 5285.846 / p95 9615.150.
- Decision:
  - Reject and revert. Mixed-cutoff 16-wide grouping is correct but only converts a tiny amount of the remaining work, does not change run output shape, and is lost in timing noise.
  - Lesson for V163: target a larger structural source of duplicate row coverage/run production, not a narrow adjacent-16 read grouping.

## V161 - mixed-cell feature diagnostic

- Status: diagnostic.
- Code shape:
  - No detector behavior change.
  - Runs current reverted baseline with row-stage and emit-detail profiling plus `--cell-features`.
  - Captures per-frame timing/work stats and `cell_features_8x8.csv` so mixed/low-range cells can be compared against CC-run touch and detection-bbox overlap before proposing another pruning rule.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v161-mixed-cell-features/20260708T000814Z_e6f8e2257853_04143ec63568_688341d44130/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v161_mixed_cell_features:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --cell-features --out metrics/cm5-fastedge-runs-v161-mixed-cell-features --allow-fail`
- Result:
  - 78 frames, 1366 detections.
  - `detect_wall` p95 2.030730 ms; `internal_total` p95 2.011994 ms.
  - `mask_prep` p95 0.384901 ms.
  - `emit_trace_cc_runs` p95 1.093019 ms.
  - `trace_slab_cell_fill` p95 0.408163 ms.
  - `trace_slab_scan` p95 0.043908 ms.
  - `trace_publish` p95 0.743660 ms.
  - `trace_publish_row_emit` p95 0.452631 ms.
  - `trace_relabel` p95 0.179340 ms.
  - `roi_quads` p95 0.194477 ms.
  - `decode_post` p95 0.305890 ms.
  - `final_postprocess` p95 0.100741 ms.
  - Work-shape p95s: `direct_active_cells` 2070.450, `direct_full_active_cells` 220.000, `direct_partial_active_cells` 1951.050, `cc_run_count` 9615.150.
  - Worst emit frames: `j2` 1.358833 ms, `cap001` 1.269056 ms, `j1` 1.161351 ms, `j5` 1.100574 ms, `j3` 1.091686 ms.
  - Pearson correlation versus `emit_trace_cc_runs_us`: `direct_partial_active_cells` 0.928, `cc_run_count` 0.920, `trace_slab_cell_fill_us` 0.924, `trace_publish_row_emit_us` 0.937, `trace_emit_raw_mixed_masks` 0.907, `mask_pixels` 0.849.
  - Corrected cell-feature parse: 744000 8x8 cells total, 267527 touched by current runs. Local range is not a safe pruning signal by itself: even `range < 10` would touch 81198 cells and 50842 risk cells that overlap a detection bbox or corner marker, spanning all 78 labels. `range < 14` would remove 38.2% of touched cells but has 60717 risk cells across all 78 labels.
  - No-overlap touched cells are real dead-work candidates, but the current feature capture identifies them only after detections. It is evidence for emitter/active-cell shape work, not an online detector rule yet.
- Decision:
  - Do not promote any local-range/neighbor-range prune from this diagnostic; it would likely cut through real tag support.
  - V162 should target the hot shape directly: partial mixed-cell row emission / grouping / row-publish duplication, because emit time is dominated by partial active cells, raw mixed masks, and generated row runs rather than the cheap slab scan.

## V160 - merge-gap-1 slab-bitset scan

- Status: rejected code probe; code and temporary equivalence test reverted after CM5 paired A/B.
- Code shape:
  - Added opt-in env gate `FASTEDGE_DIRECT_SLAB_BITSET_GAP1_SCAN=1`.
  - In the fast slab-bitset scan branch, when `merge_gap == 1`, scan row words with a local pending sentinel instead of the generic `Option<(usize, usize)>` pending helper.
  - Kept identical row words, run intervals, row offsets, labels, and downstream detector behavior.
  - Added a temporary unit equivalence test for zero rows, adjacent runs, one-pixel/two-pixel gaps, and word-boundary cases; test passed locally before CM5 and was removed with the rejected code.
  - This retested the old V65 idea on the current baseline; it still did not promote.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v160-gap1-scan/20260708T000340Z_e6f8e2257853_8db66e7d085a_f4508ef5a991/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v160_default:' --case 'v160_gap1_scan:FASTEDGE_DIRECT_SLAB_BITSET_GAP1_SCAN=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v160-gap1-scan --allow-fail`
- Result:
  - All six cases preserved 1366 detections.
  - Detection-set diff versus `v160_default_r01` was empty for every default and gap1 case.
  - Default `detect_wall` p95s: 1.765679 ms, 1.894633 ms, 1.750380 ms.
  - Gap1 `detect_wall` p95s: 2.259022 ms, 1.788833 ms, 1.831620 ms.
  - Default `emit_trace_cc_runs` p95s: 0.917078 ms, 1.028254 ms, 0.888157 ms.
  - Gap1 `emit_trace_cc_runs` p95s: 1.367077 ms, 0.945420 ms, 0.930159 ms.
  - Default `trace_publish` p95s: 0.576883 ms, 0.642757 ms, 0.615711 ms.
  - Gap1 `trace_publish` p95s: 1.028010 ms, 0.600990 ms, 0.603426 ms.
- Decision:
  - Rejected and reverted. The specialized scanner was semantically safe but did not improve paired CM5 p95 and produced a bad first-repeat tail. The scanner/pending-helper path is not the current lever.

## V159 - clean default slab-bitset branch split

- Status: rejected code probe; code reverted after CM5 A/B and paired 3-run verify.
- Code shape:
  - Added opt-in env gate `FASTEDGE_DIRECT_SLAB_BITSET_CLEAN_DEFAULT_FASTPATH=1`.
  - In `emit_threshold_active_cell_slab_bitset_run_entries`, use a clean-default branch only when the current default bitset shape is active:
    - no profiling,
    - dirty scan off,
    - nonzero row scan off,
    - scan-all-rows on,
    - fast scan on.
  - The branch kept the same active cells, bit construction, row offsets, run emission, row labels, and downstream detector stages; it only removed dead dirty/nonzero/scan-choice checks from hot loops.
- CM5 artifact:
  - Initial A/B: `metrics/cm5-fastedge-runs-v159-clean-bitset-fastpath/20260707T235557Z_e6f8e2257853_d3386cfaea7f_a2e93a9e99c7/`
  - Clean-only 3-run verify: `metrics/cm5-fastedge-runs-v159-clean-bitset-verify/20260707T235632Z_e6f8e2257853_d3386cfaea7f_a2e93a9e99c7/`
  - Paired 3-run A/B: `metrics/cm5-fastedge-runs-v159-clean-bitset-paired3/20260707T235703Z_e6f8e2257853_d3386cfaea7f_a2e93a9e99c7/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v159_default:' --case 'v159_clean_bitset:FASTEDGE_DIRECT_SLAB_BITSET_CLEAN_DEFAULT_FASTPATH=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v159-clean-bitset-fastpath --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v159_default_pair:' --case 'v159_clean_pair:FASTEDGE_DIRECT_SLAB_BITSET_CLEAN_DEFAULT_FASTPATH=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v159-clean-bitset-paired3 --allow-fail`
- Result:
  - Initial one-repeat A/B preserved 1366 detections with empty detection-set diff:
    - `v159_default` `detect_wall` p95: 2.166310 ms; `emit_trace_cc_runs` p95: 1.156558 ms; `trace_publish` p95: 0.845191 ms.
    - `v159_clean_bitset` `detect_wall` p95: 1.876385 ms; `emit_trace_cc_runs` p95: 0.954700 ms; `trace_publish` p95: 0.613617 ms.
  - Clean-only 3-run verify preserved 1366 detections but did not meet target:
    - `detect_wall` p95s: 2.143366 ms, 1.844367 ms, 1.816091 ms.
    - `internal_total` p95s: 2.120551 ms, 1.824717 ms, 1.800422 ms.
  - Paired 3-run A/B preserved 1366 detections and empty detection-set diffs, but clean was not a stable win:
    - default `detect_wall` p95s: 1.906979 ms, 1.800532 ms, 1.800233 ms.
    - clean `detect_wall` p95s: 1.973958 ms, 1.835736 ms, 1.965031 ms.
    - default `emit_trace_cc_runs` p95s: 0.967796 ms, 0.911893 ms, 0.977869 ms.
    - clean `emit_trace_cc_runs` p95s: 1.064729 ms, 0.968939 ms, 1.017618 ms.
- Decision:
  - Rejected and reverted. The branch split was semantically safe, but paired 3-run CM5 timing showed worse wall and `emit_trace_cc_runs` p95, so the duplicated clean-default path is not worth keeping.

## V158 - row-major slab-bitset fill

- Status: rejected code probe; code reverted after CM5 A/B.
- Code shape:
  - Added env gate `FASTEDGE_DIRECT_SLAB_BITSET_ROW_MAJOR_FILL=1`.
  - In `emit_threshold_active_cell_slab_bitset_run_entries`, optionally precompute per-band fill items and fill the same slab bitset row-major instead of cell-major.
  - Kept the same slab scan and downstream label path; intended output was identical (`cc_run_count`, labels, ROIs, detections should match).
  - Profiling mode fell back to the existing path so V150/V155 counters remained meaningful.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v158-row-major-bitset-fill/20260707T232250Z_e6f8e2257853_79e02dcae872_3a5e2fa123de/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v158_default:' --case 'v158_row_major:FASTEDGE_DIRECT_SLAB_BITSET_ROW_MAJOR_FILL=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v158-row-major-bitset-fill --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Detection-set diff versus default was empty:
    - `v158_row_major_missing_vs_v158_default.txt`: 0 lines.
    - `v158_row_major_extra_vs_v158_default.txt`: 0 lines.
    - Row-level missing/extra files: 0 lines.
  - `v158_default`:
    - `detect_wall` p95: 1.752362 ms.
    - `internal_total` p95: 1.737480 ms.
    - `mask_prep` p95: 0.380265 ms.
    - `emit_trace_cc_runs` p95: 0.960300 ms.
    - `trace_publish` p95: 0.617422 ms.
    - `decode_post` p95: 0.288728 ms.
  - `v158_row_major`:
    - `detect_wall` p95: 1.929488 ms.
    - `internal_total` p95: 1.911592 ms.
    - `mask_prep` p95: 0.398491 ms.
    - `emit_trace_cc_runs` p95: 1.017583 ms.
    - `trace_publish` p95: 0.655778 ms.
    - `decode_post` p95: 0.304061 ms.
- Decision:
  - Rejected and reverted. Row-major traversal preserved exact detector output, but worsened `emit_trace_cc_runs`, `trace_publish`, and wall p95. The current cell-major slab-bitset fill remains the baseline.

## V157 - cache band-loop row-stage env gates

- Status: rejected code probe; code reverted after first CM5 run.
- Code shape:
  - In `ThresholdActiveCellBandEntryRunLabeler::apply`, cache stable row-stage env gates once before the per-band loop:
    - `threshold_active_cell_empty_band_skip_enabled()`
    - `threshold_active_cell_slab_support_filter_enabled()`
    - `threshold_active_cell_slab_emit_rows_enabled()`
    - `threshold_active_cell_slab_bitset_rows_enabled()`
    - `threshold_active_cell_slab_bitset_hybrid_max_active_cells()`
  - Use cached locals inside the loop instead of re-reading `OnceLock` helpers for every 8-row band.
  - Intended behavior is unchanged: same branch choices, same active cells, same runs, same labels.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v157-band-env-cache/20260707T231402Z_e6f8e2257853_4ea326cf35e5_79d2b39d8bb8/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v157_band_env_cache:' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v157-band-env-cache --allow-fail`
- Result:
  - Preserved 1366 detections.
  - `detect_wall` p95: 2.080963 ms.
  - `internal_total` p95: 2.013170 ms.
  - `mask_prep` p95: 0.402415 ms.
  - `emit_trace_cc_runs` p95: 1.055568 ms.
  - `trace_publish` p95: 0.673457 ms.
  - `decode_post` p95: 0.287650 ms.
- Decision:
  - Rejected and reverted. The helper-call/cache cleanup did not reduce the row-stage enough and worsened wall tail; V158 should use the explorer's more structurally different row-major bitset-fill probe instead.

## V156 - slab-fill substage detail refresh

- Status: completed diagnostic.
- Code shape:
  - No code changes.
  - Runs current reverted baseline with row-stage profile, emit-detail counters, and `FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1` to split `trace_slab_cell_fill`.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v156-slab-fill-detail/20260707T231034Z_e6f8e2257853_20e5c1b4dbc7_e8e30074cc04/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v156_slab_fill_detail:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1,FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v156-slab-fill-detail --allow-fail`
- Result:
  - Preserved 1366 detections.
  - Intrusive profiled wall timing:
    - `detect_wall` p95: 5.547820 ms.
    - `emit_trace_cc_runs` p95: 4.359332 ms.
    - `trace_publish` p95: 4.050956 ms.
  - Slab-fill detail p95:
    - `trace_publish_row_emit`: 3.674672 ms.
    - `trace_slab_cell_fill`: 3.616605 ms.
    - `trace_slab_bit_read`: 0.525582 ms.
    - `trace_slab_run_push`: 0.463642 ms.
    - `trace_slab_profile`: 0.615383 ms.
    - `trace_slab_cell_fill_unaccounted`: 1.922200 ms.
    - `trace_slab_scan`: 0.040284 ms.
  - Work counters match V155 shape:
    - `trace_emit_single_bitmask16_rows` p95: 15088.800.
    - `trace_emit_grouped_mask_rows` p95: 7488.800.
    - `trace_emit_single16_mixed_masks` p95: 8394.150.
    - `trace_emit_grouped_mixed_masks` p95: 4195.650.
- Decision:
  - Completed diagnostic. The timers are too intrusive for wall comparisons, but they show bit reads and run pushes are both real costs while a large loop/control/accounting bucket remains around mixed-mask handling.
  - V157 should target the runtime row-emitter hot loop without changing mask semantics, likely by removing no-op profile branches/accounting from the non-profile default path or reducing mixed-mask expansion overhead.

## V155 - reverted baseline row-stage detail refresh

- Status: completed diagnostic.
- Code shape:
  - No code changes beyond the kept diagnostic counters already present.
  - Runs current post-V153/V154-revert baseline with row-stage and emit-detail profiling enabled to identify the next real `emit_trace_cc_runs` target.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v155-row-detail-refresh/20260707T230941Z_e6f8e2257853_20e5c1b4dbc7_e8e30074cc04/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v155_row_detail:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v155-row-detail-refresh --allow-fail`
- Result:
  - Preserved 1366 detections.
  - Profiled wall timing:
    - `detect_wall` p95: 1.869936 ms.
    - `internal_total` p95: 1.855722 ms.
    - `mask_prep` p95: 0.369572 ms.
    - `emit_trace_cc_runs` p95: 1.129963 ms.
    - `decode_post` p95: 0.286212 ms.
  - Row-stage split:
    - `trace_publish` p95: 0.727215 ms.
    - `trace_publish_select` p95: 0.051587 ms.
    - `trace_publish_row_emit` p95: 0.455222 ms.
    - `trace_publish_row_label` p95: 0.096119 ms.
    - `trace_slab_cell_fill` p95: 0.400015 ms.
    - `trace_slab_scan` p95: 0.038316 ms.
    - `trace_publish_unaccounted` p95: 0.291868 ms.
  - Emit work p95:
    - `direct_active_cells`: 2070.450.
    - `cc_run_count`: 9615.150.
    - `trace_emit_single_bitmask16_rows`: 15088.800.
    - `trace_emit_grouped_mask_rows`: 7488.800.
    - `trace_emit_single16_mixed_masks`: 8394.150.
    - `trace_emit_grouped_mixed_masks`: 4195.650.
    - `trace_emit_single16_zero_masks`: 5483.750.
    - `trace_emit_popcnt_le4_masks`: 3007.550.
- Decision:
  - Completed diagnostic. The main row-stage target remains slab cell fill inside row emit, not slab scan or row labeling.
  - V156 should enable the intrusive slab-fill detail timers to split cell fill into bit read, run push, profile accounting, and unaccounted control work before trying another code change.

## V154 - bitset slab row precheck

- Status: rejected code probe; code reverted after first CM5 run.
- Code shape:
  - In `crates/mask/src/row_threshold_runs.rs`, make `emit_threshold_active_cell_slab_bitset_run_entries` mirror the non-bitset slab path:
    - validate the whole gray row range once with `validate_slab_gray_rows(gray, width, y_end)?`;
    - remove repeated `row_base + width > gray.len()` checks inside grouped/single partial loops;
    - use the existing `slab_gray_row(gray, width, y)` helper after validation.
  - Intended behavior is identical: no mask threshold, run merge, label, ROI, or decode semantics change.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v154-bitset-row-precheck/20260707T230637Z_e6f8e2257853_050daa1c2f0b_fc7a3fc07c90/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v154_default:' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v154-bitset-row-precheck --allow-fail`
  - If the first run preserves 1366 and improves `emit_trace_cc_runs`, verify with three repeats against the same code.
- Result:
  - Preserved 1366 detections.
  - `detect_wall` p95: 2.074797 ms.
  - `internal_total` p95: 2.046533 ms.
  - `mask_prep` p95: 0.437464 ms.
  - `emit_trace_cc_runs` p95: 1.103762 ms.
  - `trace_publish` p95: 0.809207 ms.
  - `decode_post` p95: 0.300671 ms.
  - Coarse work counters were unchanged:
    - `direct_active_cells` p95: 2070.450.
    - `cc_run_count` p95: 9615.150.
- Decision:
  - Rejected and reverted. The patch did not reduce the row/CC work and regressed `emit_trace_cc_runs`; repeated inner row bounds checks are not the main current bottleneck.

## V153 - weak mixed-cell exact dark-count gate

- Status: rejected code probe; code removed after CM5 verification.
- Code shape:
  - Adds env-gated weak-cell pruning in the hot `select_threshold_active_cells_default16_append` path.
  - Candidate envs:
    - `FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MIN=<count>`
    - `FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MAX_RANGE=<range>`
  - For non-full mixed cells whose cell range is at or below the configured weak range, count exact thresholded dark pixels in that 8x8 cell and reject only if the count is below the configured minimum.
  - Intended to prune zero/sparse weak mixed cells before row emission without globally raising `FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE` and without changing full/strong mixed cells.
- CM5 artifacts:
  - Sweep: `metrics/cm5-fastedge-runs-v153-weak-cell-dark-gate/20260707T225848Z_e6f8e2257853_5c7dc0920a0d_7a093188eb34/`
  - Same-binary verify: `metrics/cm5-fastedge-runs-v153-weak-cell-dark-gate-verify/20260707T230119Z_e6f8e2257853_5c7dc0920a0d_7a093188eb34/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v153_default:' --case 'v153_dark1_range11:FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MIN=1,FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MAX_RANGE=11' --case 'v153_dark1_range12:FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MIN=1,FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MAX_RANGE=12' --case 'v153_dark2_range12:FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MIN=2,FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MAX_RANGE=12' --case 'v153_dark1_range13:FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MIN=1,FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MAX_RANGE=13' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v153-weak-cell-dark-gate --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v153_default_verify:' --case 'v153_dark1_range12_verify:FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MIN=1,FASTEDGE_DIRECT_WEAK_CELL_EXACT_DARK_MAX_RANGE=12' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v153-weak-cell-dark-gate-verify --allow-fail`
- Result:
  - Sweep preserved 1366 detections in every case.
  - One-repeat wall p95s:
    - `v153_default`: 1.952134 ms.
    - `v153_dark1_range11`: 2.128015 ms.
    - `v153_dark1_range12`: 1.746503 ms.
    - `v153_dark2_range12`: 1.984976 ms.
    - `v153_dark1_range13`: 1.929986 ms.
  - Same-binary verify preserved 1366 detections in all six runs.
  - Verify wall p95s:
    - Default: 1.777917 / 1.927084 / 2.239300 ms.
    - `dark1_range12`: 1.905381 / 1.863042 / 1.806107 ms.
  - Coarse work counters were identical for default and `dark1_range12`:
    - `direct_active_cells` p95: 2070.450 in both.
    - `cc_run_count` p95: 9615.150 in both.
  - The apparent one-repeat improvement did not correspond to reduced selected-cell or CC-run work.
- Decision:
  - Rejected and reverted. The gate preserved detections but did not actually prune the row/CC workload, so the timing difference was not solid enough to promote or bake.
  - Local checks after revert:
    - `cargo fmt --check`
    - `cargo check -p eidos-examples --bin eidos_detect_image --features csv`

## V152 - row-tail control interaction sweep

- Status: rejected env probe.
- Code shape:
  - No code changes.
  - Env-only sweep on current V123-derived code with V150 diagnostics present.
  - Tests whether older individually-promising but rejected controls interact constructively on the current binary:
    - `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32`
    - `FASTEDGE_DIRECT_SPLIT_NUM=45`
    - `FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1,FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1`
  - These are not defaults; prior versions rejected each individually because three-repeat/default verification did not hold.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v152-row-tail-combo-sweep/20260707T225255Z_e6f8e2257853_20e5c1b4dbc7_e8e30074cc04/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v152_default:' --case 'v152_hybrid32:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32' --case 'v152_split45:FASTEDGE_DIRECT_SPLIT_NUM=45' --case 'v152_hybrid32_split45:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32,FASTEDGE_DIRECT_SPLIT_NUM=45' --case 'v152_hybrid32_skipcounts:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32,FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1,FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v152-row-tail-combo-sweep --allow-fail`
- Result:
  - All cases preserved 1366 detections.
  - Wall p95s:
    - `v152_default`: 1.784191 ms.
    - `v152_hybrid32`: 1.794832 ms.
    - `v152_split45`: 1.948706 ms.
    - `v152_hybrid32_split45`: 2.174607 ms.
    - `v152_hybrid32_skipcounts`: 2.034002 ms.
  - Key stage p95s:
    - Default: `emit_trace_cc_runs` 0.969263 ms, `trace_publish` 0.646036 ms, `mask_prep` 0.370042 ms, `decode_post` 0.301403 ms.
    - Hybrid32: `emit_trace_cc_runs` 0.932132 ms, `trace_publish` 0.669062 ms, `mask_prep` 0.394910 ms, `decode_post` 0.288121 ms.
    - Split45: `emit_trace_cc_runs` 1.164102 ms, `trace_publish` 0.629667 ms, `mask_prep` 0.422756 ms, `decode_post` 0.279105 ms.
    - Hybrid32+split45: `emit_trace_cc_runs` 1.365855 ms, `trace_publish` 1.013054 ms, `mask_prep` 0.382968 ms, `decode_post` 0.299258 ms.
    - Hybrid32+skipcounts: `emit_trace_cc_runs` 1.087141 ms, `trace_publish` 0.740574 ms, `mask_prep` 0.403395 ms, `decode_post` 0.277432 ms.
  - The combinations worsened row-stage tail risk. Split45 and hybrid32+split45 had large max spikes (`detect_wall` max 4.440445 ms and 5.002555 ms respectively).
- Decision:
  - Rejected. No env combo beat the default one-repeat wall p95, and the same publish-tail instability seen in V137/V151 reappeared. No env/default change stayed.

## V151 - NEON hetero16 active-cell grouping

- Status: rejected code probe.
- Code shape:
  - Adds opt-in env gate `FASTEDGE_DIRECT_AUTO_GROUP16=1`.
  - Extends auto grouping to adjacent 16-wide partial cells with any cutoff, up to four cells / 64 bits.
  - Adds an aarch64 NEON grouped reader for those 16-wide heterogeneous-cutoff groups.
  - Intended behavior is unchanged: same active cells, same per-pixel cutoff predicate, different row-emitter batching only.
- CM5 artifact:
  - Profiled A/B: `metrics/cm5-fastedge-runs-v151-hetero16-grouping/20260707T224540Z_e6f8e2257853_3e6270e0f290_5821655c51b1/`
  - Runtime A/B: `metrics/cm5-fastedge-runs-v151-hetero16-grouping-runtime/20260707T224613Z_e6f8e2257853_3e6270e0f290_5821655c51b1/`
  - Baked-default verify: `metrics/cm5-fastedge-runs-v151-hetero16-grouping-baked/20260707T224741Z_e6f8e2257853_f8e396651ba4_9f273f666280/`
- Command shape:
  - Profiled A/B: `scripts/cm5-one-pass-detector-test.sh --case 'v150_default_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --case 'v151_hetero16_grouping:FASTEDGE_DIRECT_AUTO_GROUP16=1,FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v151-hetero16-grouping --allow-fail`
  - Runtime A/B: `scripts/cm5-one-pass-detector-test.sh --case 'v150_default_runtime:' --case 'v151_hetero16_grouping_runtime:FASTEDGE_DIRECT_AUTO_GROUP16=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v151-hetero16-grouping-runtime --allow-fail`
  - Baked-default verify: `scripts/cm5-one-pass-detector-test.sh --case 'v151_hetero16_grouping_baked:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v151-hetero16-grouping-baked --allow-fail`
- Result:
  - Profiled A/B preserved 1366 detections in both cases.
  - Profiled default p95s: wall 1.866939 ms, `emit_trace_cc_runs` 1.064480 ms, `trace_publish` 0.697142 ms, `trace_publish_row_emit` 0.450497 ms, `trace_slab_cell_fill` 0.397956 ms.
  - Profiled V151 p95s: wall 1.817654 ms, `emit_trace_cc_runs` 1.008850 ms, `trace_publish` 0.676027 ms, `trace_publish_row_emit` 0.403147 ms, `trace_slab_cell_fill` 0.342541 ms.
  - V151 moved the intended work: `trace_emit_single_bitmask16_rows` p95 dropped 15088.800 -> 5383.200; `trace_emit_grouped_mask_rows` p95 rose 7488.800 -> 9656.000; `trace_emit_raw_mixed_masks` p95 dropped 12488.850 -> 9693.900.
  - Runtime A/B preserved 1366 detections in all repeats. Default wall p95s: 1.806840, 1.962045, 1.799261 ms. V151 wall p95s: 1.892983, 1.833253, 1.763322 ms. Average wall p95 improved slightly, 1.856049 -> 1.829853 ms, but one repeat regressed.
  - Baked-default verify preserved 1366 detections but failed timing: wall p95s 2.192373, 2.014793, 1.858366 ms.
- Decision:
  - Rejected and reverted. The mechanism was real in profiled/runtime A/B, but the baked default did not hold and regressed beyond the current baseline. Do not keep `FASTEDGE_DIRECT_AUTO_GROUP16` as a default or stale opt-in branch.

## V150 - source-split emit mask counters

- Status: completed diagnostic.
- Code shape:
  - Adds source-split counters to `ThresholdActiveCellBandRunEmitProfile` and exports them through the detector CSV/stage-summary path.
  - New counters split grouped mask-row outcomes from single 16-wide partial-cell outcomes:
    - `trace_emit_grouped_mask_rows`
    - `trace_emit_grouped_zero_masks`
    - `trace_emit_grouped_full_masks`
    - `trace_emit_grouped_mixed_masks`
    - `trace_emit_single16_zero_masks`
    - `trace_emit_single16_full_masks`
    - `trace_emit_single16_mixed_masks`
  - Also fixes accounting so the slab-bitset single-16 branch increments `trace_emit_single_bitmask16_rows`; previously that counter was incomplete for the active bitset path.
  - No detector behavior change intended.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v150-source-split-emit-counters/20260707T224149Z_e6f8e2257853_20e5c1b4dbc7_e8e30074cc04/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v150_source_split_emit_counters:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v150-source-split-emit-counters --allow-fail`
- Result:
  - CM5 diagnostic preserved 1366 detections.
  - Profiled wall p95: 1.980373 ms; profiled internal p95: 1.963879 ms.
  - Key stage p95s: `mask_prep` 0.377876 ms, `emit_trace_cc_runs` 1.134065 ms, `trace_publish` 0.775917 ms, `trace_publish_row_emit` 0.445408 ms, `trace_slab_cell_fill` 0.393105 ms, `trace_slab_scan` 0.043506 ms, `trace_relabel` 0.186727 ms, `roi_quads` 0.197353 ms, `decode_post` 0.288543 ms, `final_postprocess` 0.084325 ms.
  - Work-counter p95s:
    - `trace_emit_single_bitmask16_rows` 15088.800.
    - `trace_emit_grouped_mask_rows` 7488.800.
    - `trace_emit_single16_zero_masks` 5483.750.
    - `trace_emit_single16_full_masks` 2757.900.
    - `trace_emit_single16_mixed_masks` 8394.150.
    - `trace_emit_grouped_zero_masks` 1834.100.
    - `trace_emit_grouped_full_masks` 1437.050.
    - `trace_emit_grouped_mixed_masks` 4195.650.
  - Worst emit frame remained `j2`: `emit_trace_cc_runs` 1.408315 ms, `trace_slab_cell_fill` 0.528054 ms, `trace_emit_single_bitmask16_rows` 24032, `trace_emit_single16_mixed_masks` 13110, `trace_emit_grouped_mask_rows` 6000.
- Decision:
  - Completed diagnostic. Pure zero skipping is insufficient because the p95 single16 work is mostly mixed masks. V151 should try to batch adjacent 16-wide single cells before more slab-write specialization, because direct 16-bit slab OR was already rejected in V103.

## V149 - slab fill detail profile refresh

- Status: completed diagnostic.
- Code shape:
  - No detector code changes.
  - Runs current V123-derived baseline with `FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1` to split `trace_slab_cell_fill` into bit-read/run-push/profile/unaccounted buckets.
  - This is expected to add profiling overhead and is not a runtime baseline.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v149-slab-fill-detail-profile/20260707T223513Z_e6f8e2257853_ed2605301486_f5df1616ec23/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v149_slab_fill_detail_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v149-slab-fill-detail-profile --allow-fail`
- Result:
  - CM5 profile preserved 1366 detections.
  - Profiled wall p95: 5.418488 ms; this is not a runtime baseline because detail timers are very expensive.
  - Key p95s: `emit_trace_cc_runs` 4.470519 ms, `trace_publish` 4.059607 ms, `trace_publish_row_emit` 3.615315 ms, `trace_slab_cell_fill` 3.551031 ms, `trace_slab_scan` 0.043465 ms, `trace_publish_row_label` 0.096054 ms, `trace_relabel` 0.182022 ms.
  - Detail split p95s: `trace_slab_bit_read` 0.482794 ms, `trace_slab_run_push` 0.452829 ms, `trace_slab_profile` 0.554637 ms, `trace_slab_cell_fill_unaccounted` 1.936853 ms.
  - Work counters stayed in the V146 shape: `trace_emit_single_bitmask16_rows` p95 14885.600, `trace_emit_raw_zero_masks` p95 6170.150, `trace_emit_raw_mixed_masks` p95 12488.850, `trace_emit_row_runs` p95 9615.150.
- Decision:
  - Completed diagnostic. The row scan itself is small; next probes should target per-active-cell bit materialization or ways to avoid reading/processing dead zero/mixed cells.

## V148 - fused slab bitset row label

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`, env-gated by `FASTEDGE_DIRECT_FUSED_SLAB_LABEL=1`.
  - Only targets the hot no-support-filter slab-bitset branch with in-place range labeling available.
  - Labels each emitted slab-bitset row immediately after that row is scanned into component runs, avoiding the separate post-emit row-offset walk for that branch.
  - Existing support-filter, event-sink, row-span, and non-bitset slab paths remain on the old flow.
- CM5 artifact:
  - A/B: `metrics/cm5-fastedge-runs-v148-fused-slab-label/20260707T223030Z_e6f8e2257853_c42359642434_2c106dcbf244/`
  - Baked-default verify: `metrics/cm5-fastedge-runs-v148-fused-slab-label-default/20260707T223156Z_e6f8e2257853_3c3c4d8962c5_8eb8866c3459/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_fused_slab_label_default:' --case 'v148_fused_slab_label:FASTEDGE_DIRECT_FUSED_SLAB_LABEL=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v148-fused-slab-label --allow-fail`
- Result:
  - A/B preserved 1366 detections in both default and gated cases.
  - A/B default wall p95s: 1.783781, 1.807083, 1.851821 ms.
  - A/B V148 gated wall p95s: 1.776815, 1.744067, 1.763923 ms.
  - A/B default `emit_trace_cc_runs` p95s: 0.928521, 0.896132, 0.941666 ms.
  - A/B V148 gated `emit_trace_cc_runs` p95s: 0.925657, 0.924274, 0.958746 ms.
  - Baked-default verify preserved 1366 detections but did not hold: wall p95s 1.968996, 2.108530, 1.842764 ms.
  - Baked-default `emit_trace_cc_runs` p95s from overview/stage shape were not an improvement enough to justify keeping a noisy default.
- Decision:
  - Rejected and reverted. The explicit A/B looked mildly positive, but baking the env as the default regressed badly; no V148 code or env default stayed.

## V147 - force direct trace row spans

- Status: rejected env probe.
- Code shape:
  - Env-only probe from current V123-derived code.
  - Forces `FASTEDGE_DIRECT_TRACE_ROW_SPANS=1` so the direct trace path uses the sparse active-cell row-span exact-run publisher instead of the current full-frame fallback.
  - Hypothesis from V146: all frames currently report `trace_roi_scope_full_frame=1`, while profiled publish p95 is dominated by row emit/slab cell fill. Row spans may avoid dead full-frame cell fill without changing the mask predicate.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v147-force-row-spans/20260707T222501Z_e6f8e2257853_ed2605301486_f5df1616ec23/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_rowspan_default:' --case 'v147_force_row_spans:FASTEDGE_DIRECT_TRACE_ROW_SPANS=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v147-force-row-spans --allow-fail`
- Result:
  - Default preserved 1366 detections; V147 returned 1367 detections.
  - Default wall p95s: 1.781493, 2.014061, 1.746592 ms.
  - V147 wall p95s: 3.917538, 3.802460, 3.850084 ms.
  - Default `emit_trace_cc_runs` p95s: 0.936046, 1.039522, 0.942750 ms.
  - V147 `emit_trace_cc_runs` p95s: 2.969541, 2.891556, 2.904472 ms.
  - Default `trace_publish` p95s: 0.645214, 0.659702, 0.601337 ms.
  - V147 `trace_publish` p95s: 1.121285, 1.117230, 1.136146 ms.
  - V147 did reduce `append_boundary_extrema_quads` p95 from about 0.047-0.048 ms to 0.013-0.016 ms, but the row-span exact-run path exploded the component shape: `cc_label_count` p95 about 10093 versus default about 702.
- Decision:
  - Rejected. Row spans are not the speed path as currently shaped; they create too many separate labels/runs and make publish/relabel far slower despite finding one extra detection.

## V146 - current publish profile refresh

- Status: diagnostic.
- Code shape:
  - No detector code changes.
  - Runs current V123-derived baseline with `FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1` to refresh publish/row-stage sub-buckets after V145 was rejected and reverted.
  - This is expected to add profiling overhead and is not a runtime baseline.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v146-publish-profile/20260707T222406Z_e6f8e2257853_ed2605301486_f5df1616ec23/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v146_publish_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v146-publish-profile --allow-fail`
- Result:
  - CM5 profile preserved 1366 detections.
  - Profiled wall p95: 1.924400 ms; this is not a non-profiled baseline.
  - Key stage p95s: `emit_trace_cc_runs` 1.025102 ms, `trace_publish` 0.711496 ms, `trace_publish_select` 0.052568 ms, `trace_publish_row_emit` 0.439624 ms, `trace_publish_row_label` 0.093698 ms, `trace_slab_cell_fill` 0.397331 ms, `trace_slab_scan` 0.038110 ms, `trace_publish_unaccounted` 0.271829 ms, `trace_relabel` 0.186142 ms.
  - Work counters: `trace_roi_scope_full_frame` p95 1, `trace_roi_scope_used` p95 0, `trace_roi_scope_selected_area_x1000` p95 1000; current path uses full-frame scope for every frame. `trace_emit_active_cells` p95 2070.450, `trace_emit_partial_cells` p95 1951.050, `trace_emit_single_bitmask16_rows` p95 14885.600, `trace_emit_row_runs` p95 9615.150.
- Decision:
  - Completed diagnostic. V147 should test forcing direct row spans because V146 shows the current path is always full-frame scoped and row emit/slab cell fill dominate publish.

## V145 - parallel cell16 stats probe

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`, env-gated by `FASTEDGE_PAR_CELL16_STATS=1`.
  - Splits the aarch64 `cell_size == 16` image-cell stats fill into top/bottom Rayon row bands when the frame is at least 640x480 and there are at least 16 cell rows.
  - The serial row worker remains the fallback; the parallel path writes disjoint `cell_sums`, `cell_mins`, and `cell_maxs` slices and should preserve exact mask data.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v145-parallel-cell16-stats/20260707T222053Z_e6f8e2257853_6bba155e5981_f9c5a4b85e23/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_cell16_stats_default:' --case 'v145_parallel_cell16_stats:FASTEDGE_PAR_CELL16_STATS=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v145-parallel-cell16-stats --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Default wall p95s: 1.762435, 1.840912, 1.854387 ms.
  - V145 wall p95s: 2.059088, 2.115414, 1.856490 ms.
  - Default `mask_prep` p95s: 0.377118, 0.393980, 0.398432 ms.
  - V145 `mask_prep` p95s: 0.470305, 0.458400, 0.402595 ms.
  - Default `mask_cell_stats` p95s: 0.219450, 0.236200, 0.244450 ms.
  - V145 `mask_cell_stats` p95s: 0.332450, 0.328650, 0.252000 ms.
  - Default `emit_trace_cc_runs` p95s: 0.943365, 0.951504, 0.985950 ms.
  - V145 `emit_trace_cc_runs` p95s: 1.084424, 1.090779, 0.939801 ms.
- Decision:
  - Rejected and reverted. Two-way Rayon splitting of cell16 stats is too expensive/contended on CM5 and worsens mask prep p95; no code stayed.

## V144 - compact mask16 run descriptor LUT

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`, refining rejected V143 while keeping the same env gate `FASTEDGE_DIRECT_MASK16_RUN_LUT=1`.
  - Shrinks each mask descriptor from separate start/end arrays to packed 8-bit lanes (`start` nibble + `len` nibble), reducing table footprint/cache pressure while preserving the same raw-run pending merge semantics.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v144-mask16-run-lut-compact/20260707T221310Z_e6f8e2257853_f48ba6dfd8fa_a444a48ca74c/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_mask16_lut_compact_default:' --case 'v144_mask16_run_lut_compact:FASTEDGE_DIRECT_MASK16_RUN_LUT=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v144-mask16-run-lut-compact --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Default wall p95s: 1.814311, 1.764547, 1.767140 ms.
  - V144 wall p95s: 1.778576, 2.181081, 2.416116 ms.
  - Default `emit_trace_cc_runs` p95s: 0.915010, 0.966582, 0.916095 ms.
  - V144 `emit_trace_cc_runs` p95s: 1.021546, 1.381732, 1.547676 ms.
  - Default `trace_publish` p95s: 0.618762, 0.609368, 0.635239 ms.
  - V144 `trace_publish` p95s: 0.725215, 1.056806, 1.043764 ms.
- Decision:
  - Rejected and reverted. Compacting the LUT made row-stage p95 worse in all repeats; the LUT approach is not worth keeping.

## V143 - mask16 run descriptor LUT

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`, env-gated by `FASTEDGE_DIRECT_MASK16_RUN_LUT=1`.
  - Adds a lazy `u16` mask-to-run descriptor table for `push_bitmask16_component_run_entries`, replacing the per-call trailing-zero/trailing-one mixed-mask decode loop with a descriptor lookup plus a short run loop.
  - The first probe activates only when `fill_run_gaps` is off, preserving the current pending-merge semantics by still calling `push_pending_component_run_entry` for each raw descriptor run.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v143-mask16-run-lut/20260707T221110Z_e6f8e2257853_d87f2beffaa5_5eb8427143a7/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_mask16_lut_default:' --case 'v143_mask16_run_lut:FASTEDGE_DIRECT_MASK16_RUN_LUT=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v143-mask16-run-lut --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Default wall p95s: 1.940752, 2.156211, 1.737318 ms.
  - V143 wall p95s: 1.869068, 1.785892, 2.281414 ms.
  - Default `emit_trace_cc_runs` p95s: 1.035558, 1.252472, 0.950665 ms.
  - V143 `emit_trace_cc_runs` p95s: 0.997551, 1.003001, 1.409755 ms.
  - Default `trace_publish` p95s: 0.688622, 0.902695, 0.575372 ms.
  - V143 `trace_publish` p95s: 0.648294, 0.647773, 0.902553 ms.
- Decision:
  - Rejected as written. The descriptor LUT improved two repeats but regressed the third badly; likely table footprint/cache pressure. V144 keeps the idea but compacts the descriptor.

## V142 - grouped same-cutoff mask parser

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`, env-gated by `FASTEDGE_DIRECT_GROUPED_MASK_HOT_PUSH=1`.
  - Adds a hot parser for grouped same-cutoff 32/48/64-bit masks in `emit_threshold_active_cell_slab_run_entries`, mirroring the V123 16-bit specialization but for grouped masks that still use the generic `push_bitmask_component_run_entries` helper.
  - Intended behavior is unchanged for the tested default shape: same bits, same pending merge, same optional gap fill handling.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v142-grouped-hot-push/20260707T220736Z_e6f8e2257853_32d93c466852_f24c15a2507f/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_grouped_hot_default:' --case 'v142_grouped_hot_push:FASTEDGE_DIRECT_GROUPED_MASK_HOT_PUSH=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v142-grouped-hot-push --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Default wall p95s: 2.159651, 1.744836, 1.755162 ms.
  - V142 wall p95s: 1.733021, 1.937374, 1.787754 ms.
  - Default `emit_trace_cc_runs` p95s: 1.060581, 0.939256, 0.907786 ms.
  - V142 `emit_trace_cc_runs` p95s: 0.927472, 1.067463, 0.960897 ms.
  - Default `trace_publish` p95s: 0.698916, 0.610812, 0.557093 ms.
  - V142 `trace_publish` p95s: 0.598552, 0.649347, 0.624185 ms.
- Decision:
  - Rejected and reverted. The grouped parser helped only the noisy first repeat; the cleaner repeats regressed in row-stage p95. No V142 code stays.

## V141 - bitset full-cell template dirty window

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`, refining rejected V140.
  - Keep the V140 full-cell row template idea, but track the touched word window and OR only that word range into each slab row.
  - Intended behavior is unchanged under the default tested shape: same full-cell bits end up in the same slab rows before scan.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v141-bitset-full-template-window/20260707T220222Z_e6f8e2257853_9c956c43ca2d_f0fdc771e258/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_full_template_window_default:' --case 'v141_full_template_window:FASTEDGE_DIRECT_SLAB_BITSET_FULL_TEMPLATE=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v141-bitset-full-template-window --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Default wall p95s: 1.786569, 1.813803, 1.746507 ms.
  - V141 wall p95s: 2.261946, 1.887372, 2.144627 ms.
  - Default `emit_trace_cc_runs` p95s: 0.962736, 0.974371, 0.937012 ms.
  - V141 `emit_trace_cc_runs` p95s: 1.299993, 0.952932, 1.290351 ms.
  - Default `trace_publish` p95s: 0.642984, 0.598385, 0.614988 ms.
  - V141 `trace_publish` p95s: 0.775627, 0.622413, 0.937877 ms.
- Decision:
  - Rejected and reverted. Narrowing the full-cell template OR window still worsened detector p95 and row-stage p95 in two of three repeats. No V140/V141 code stays.

## V140 - bitset full-cell row template

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`, env-gated by `FASTEDGE_DIRECT_SLAB_BITSET_FULL_TEMPLATE=1`.
  - In `emit_threshold_active_cell_slab_bitset_run_entries`, collect full-cell ranges into a per-band row template and OR that template into each slab row once, instead of setting the same full-cell range for every row immediately.
  - Intended behavior is unchanged under the default tested shape: same slab bitset, same scan, same row offsets and labels. The probe is guarded to the default non-dirty/nonzero bitset path.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v140-bitset-full-template/20260707T220025Z_e6f8e2257853_d9488fb457b4_10f332a8738e/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_full_template_default:' --case 'v140_full_template:FASTEDGE_DIRECT_SLAB_BITSET_FULL_TEMPLATE=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v140-bitset-full-template --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Default wall p95s: 2.327688, 2.014476, 1.945814 ms.
  - V140 wall p95s: 2.059060, 1.750481, 2.402766 ms.
  - Default `emit_trace_cc_runs` p95s: 1.414019, 1.009577, 1.107118 ms.
  - V140 `emit_trace_cc_runs` p95s: 1.163367, 0.954319, 1.476455 ms.
  - Default `trace_publish` p95s: 0.987070, 0.737988, 0.706373 ms.
  - V140 `trace_publish` p95s: 0.734113, 0.608741, 0.955848 ms.
- Decision:
  - Rejected. The naive full-row template helped two repeats but lost the third badly and did not produce a stable p95 win. V141 refines this idea by ORing only the touched word window instead of every word.

## V139 - slab row move-drain retest

- Status: rejected env probe.
- Code shape:
  - Env-only probe from current V123-derived code.
  - Compare current bulk-copy slab row drain against `FASTEDGE_DIRECT_SLAB_BULK_DRAIN_ROWS=0`, which uses the existing per-row `Vec::append` move-drain branch in `emit_threshold_active_cell_slab_run_entries`.
  - Hypothesis: after V123 made the low-active slab fallback hot path cheaper, the old V34 bulk-copy drain may now be paying avoidable row-run copy cost.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v139-slab-row-move-drain/20260707T215714Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_bulk_drain_default:' --case 'v139_move_drain:FASTEDGE_DIRECT_SLAB_BULK_DRAIN_ROWS=0' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v139-slab-row-move-drain --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Default bulk-drain wall p95s: 1.834177, 1.752089, 2.038825 ms.
  - V139 move-drain wall p95s: 1.758146, 2.055475, 2.121860 ms.
  - Default `emit_trace_cc_runs` p95s: 1.000363, 0.939656, 1.083475 ms.
  - V139 `emit_trace_cc_runs` p95s: 0.912218, 0.980644, 1.071799 ms.
  - Default `trace_publish` p95s: 0.690178, 0.581864, 0.725141 ms.
  - V139 `trace_publish` p95s: 0.600109, 0.691237, 0.710876 ms.
- Decision:
  - Rejected. The existing move-drain branch preserved output and sometimes shaved the row stage, but it did not produce a stable detector p95 improvement and worsened wall p95 in two of three repeats. Keep current V123 bulk-drain default.

## V138 - auto split env probe

- Status: rejected env probe.
- Code shape:
  - No code changes.
  - Env-only A/B from current V123-derived code: compare default fixed split against `FASTEDGE_DIRECT_AUTO_SPLIT=1`.
  - Hypothesis: fixed split knobs are too noisy; the existing active-cell split planner may balance top/bottom row emit more reliably on hard frames.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v138-auto-split/20260707T215105Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_split_fixed_default:' --case 'v138_auto_split:FASTEDGE_DIRECT_AUTO_SPLIT=1' --repeats 2 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v138-auto-split --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Default fixed split wall p95s: 1.736756, 2.098555 ms; `emit_trace_cc_runs` p95s 0.915814, 1.130564 ms; `trace_publish` p95s 0.562864, 0.816136 ms.
  - Auto-split wall p95s: 2.090111, 1.986946 ms; `emit_trace_cc_runs` p95s 1.276645, 1.107893 ms; `trace_publish` p95s 0.674763, 0.535456 ms.
- Decision:
  - Rejected. Auto-split preserved output but did not beat the fixed split and made emit worse in both repeats.

## V137 - lower split balance env sweep

- Status: rejected env probe.
- Code shape:
  - No code changes.
  - Env-only sweep from current V123-derived code: compare default `FASTEDGE_DIRECT_SPLIT_NUM=60` against lower split points 40, 45, and 50.
  - Hypothesis from V134: the top band is heavier than the bottom in row emit; lower split points may reduce the parallel max child time better than previous 55/50/65/70 retests.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v137-lower-split-balance/20260707T214957Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
  - Split45 verify: `metrics/cm5-fastedge-runs-v137-split45-verify/20260707T215020Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_split60_default:' --case 'v137_split40:FASTEDGE_DIRECT_SPLIT_NUM=40' --case 'v137_split45:FASTEDGE_DIRECT_SPLIT_NUM=45' --case 'v137_split50:FASTEDGE_DIRECT_SPLIT_NUM=50' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v137-lower-split-balance --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v137_split45_verify:FASTEDGE_DIRECT_SPLIT_NUM=45' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v137-split45-verify --allow-fail`
- Result:
  - All cases preserved 1366 detections.
  - Sweep wall p95s: default60 1.861492 ms, split40 2.612580 ms, split45 1.707248 ms, split50 1.798219 ms.
  - Sweep stage p95s for split45: `emit_trace_cc_runs` 0.854011 ms, `trace_publish` 0.591137 ms.
  - Split45 verify did not hold: wall p95s 2.009267, 1.766406, 2.235108 ms.
- Decision:
  - Rejected. Split45 looked promising in one sweep but failed three-repeat verification; no default change stayed.

## V136 - bitset slab row slice reuse

- Status: rejected code probe.
- Code shape:
  - Reverted code probe in `crates/mask/src/row_threshold_runs.rs`, building on V123.
  - In `emit_threshold_active_cell_slab_bitset_run_entries`, reuse a prevalidated slab gray slice and row-local base offsets rather than recomputing full-frame `y * width` and checking `row_base + width <= gray.len()` inside the grouped/single active-cell row loops.
  - This is deliberately different from rejected V133: V133 touched the non-bitset slab emitter, while V134 shows the active profile has bitset slab fill hot (`trace_slab_cell_fill` p95 0.395841 ms).
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v136-bitset-slab-row-slice-reuse/20260707T214745Z_e6f8e2257853_97c141f63606_a4e49ea437dd/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v136_bitset_slab_row_slice_reuse:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v136-bitset-slab-row-slice-reuse --allow-fail`
- Result:
  - CM5 preserved 1366 detections.
  - Wall p95s: 1.803644, 1.760195, 1.861482 ms.
  - `emit_trace_cc_runs` p95s: 0.945155, 0.944759, 0.962007 ms.
  - `trace_publish` p95s: 0.596883, 0.586760, 0.677297 ms.
  - `decode_post` p95s: 0.291621, 0.303177, 0.281868 ms.
- Decision:
  - Rejected and reverted. It preserved detections but did not improve row-stage p95 over V123 strongly enough to keep.

## V135 - four-band split env probe

- Status: rejected env probe.
- Code shape:
  - No code changes.
  - Env-only A/B from current V123-derived code: compare default `FASTEDGE_DIRECT_SPLIT_BANDS=2` against `FASTEDGE_DIRECT_SPLIT_BANDS=4`.
  - Hypothesis from V134: top/bottom row emit is imbalanced (`top_row_emit` p95 0.435068 ms versus `bottom_row_emit` p95 0.307915 ms), so four bands may reduce row-stage p95 if join/merge overhead does not dominate.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v135-four-band-split/20260707T214459Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_split2_default:' --case 'v135_split4:FASTEDGE_DIRECT_SPLIT_BANDS=4' --repeats 2 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v135-four-band-split --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Default split2 wall p95s: 1.768019, 1.749576 ms; `emit_trace_cc_runs` p95s 0.889518, 0.900960 ms; `trace_publish` p95s 0.575064, 0.581329 ms.
  - Split4 wall p95s: 2.543974, 2.423693 ms; `emit_trace_cc_runs` p95s 1.572408, 1.510963 ms.
  - Split4 takes a different helper path that does not populate the standard `trace_publish` child timings, but the wall and emit regression is decisive.
- Decision:
  - Rejected. Four-band split preserved output but massively regressed row-stage/wall timing; no default change stayed.

## V134 - current row-span publish profile refresh

- Status: completed diagnostic.
- Code shape:
  - No code changes.
  - Rebuild current V123-derived code after V130/V132/V133 reverts and run with `FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1`.
  - Purpose is to refresh live row-span publish attribution: exact active selection, exact run build, merge/support, join/relabel, and opaque publish remainder.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v134-rowspan-publish-profile/20260707T214323Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v134_rowspan_publish_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v134-rowspan-publish-profile --allow-fail`
- Result:
  - CM5 preserved 1366 detections.
  - Profiled wall p95: 2.233931 ms; this is diagnostic overhead, not a runtime baseline.
  - `emit_trace_cc_runs` p95 1.089185 ms; `trace_publish` p95 0.770403 ms.
  - Publish child p95s: `trace_publish_select` 0.051159 ms, `trace_publish_row_emit` 0.435068 ms, `trace_publish_row_label` 0.092926 ms.
  - Top/bottom p95s: `trace_publish_top` 0.584442 ms, `trace_publish_bottom` 0.417253 ms; top row emit 0.435068 ms, bottom row emit 0.307915 ms.
  - `trace_publish_unaccounted` p95 0.294963 ms; per-side unaccounted is small (`top` 0.017382 ms, `bottom` 0.013049 ms), so the residual is mostly parent-side accounting/parallel wall-time shape, not a large hidden child stage.
  - `trace_slab_cell_fill` p95 0.395841 ms and `trace_slab_scan` p95 0.043504 ms.
- Decision:
  - Completed diagnostic. Next probe should test split strategy/band balancing before more tiny row-helper changes.

## V133 - slab row slice reuse

- Status: rejected code probe.
- Code shape:
  - Reverted code probe in `crates/mask/src/row_threshold_runs.rs`, building on V123.
  - In `emit_threshold_active_cell_slab_run_entries`, derive the contiguous slab gray slice once after `validate_slab_gray_rows`, then address rows by `row_index * width` inside the grouped and single-cell loops instead of repeatedly calling `slab_gray_row(gray, width, y)` / recomputing `y * width`.
  - Intended behavior is unchanged: same slab rows, same cutoffs, same bit readers, same run push and label data.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v133-slab-row-slice-reuse/20260707T214059Z_e6f8e2257853_a34c22be0203_29916b7321b8/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v133_slab_row_slice_reuse:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v133-slab-row-slice-reuse --allow-fail`
- Result:
  - CM5 preserved 1366 detections.
  - Wall p95s: 1.863995, 1.807034, 1.857912 ms.
  - `emit_trace_cc_runs` p95s: 0.941123, 0.976236, 0.962930 ms.
  - `trace_publish` p95s: 0.591765, 0.609727, 0.624142 ms.
  - `decode_post` p95s: 0.294554, 0.291683, 0.283221 ms.
- Decision:
  - Rejected and reverted. Publish looked slightly cleaner, but emit and wall p95 did not improve over V123 enough to justify keeping the code.

## V132 - nonzero bitmask16 entry push count shortcut

- Status: rejected code probe.
- Code shape:
  - Reverted code probe in `crates/mask/src/row_threshold_runs.rs`, building on V123.
  - `push_bitmask16_component_run_entries` is only called from guarded `bits != 0` sites; V132 makes that helper treat zero as debug-only invalid input, checks `bits == u16::MAX` before `count_ones()`, and returns the known full count directly when pixel counting is enabled.
  - Intended behavior is unchanged for all live callers: same run order, same pending merge behavior, same pixel totals.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v132-bitmask16-full-count-shortcut/20260707T213817Z_e6f8e2257853_8d6145ac6709_8d9ee50409b5/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v132_bitmask16_full_count_shortcut:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v132-bitmask16-full-count-shortcut --allow-fail`
- Result:
  - CM5 preserved 1366 detections.
  - Wall p95s: 1.962347, 1.979338, 1.857810 ms.
  - `emit_trace_cc_runs` p95s: 1.083665, 1.058987, 0.966288 ms.
  - `trace_publish` p95s: 0.774500, 0.628706, 0.611705 ms.
  - `decode_post` p95s: 0.285319, 0.319517, 0.295212 ms.
- Decision:
  - Rejected and reverted. The small count shortcut preserved detections but did not improve row-stage p95 relative to V123; no V132 code stayed.

## V131 - exact component runs env probe

- Status: rejected env probe.
- Code shape:
  - No code changes.
  - Env-only A/B from V123: compare default row-span exact run path against `FASTEDGE_DIRECT_EXACT_COMPONENT_RUNS=1`.
  - Hypothesis: the row-span trace path currently emits exact row runs then sort/merges into `cc_runs`; the exact-component path may emit directly into component runs and row offsets, removing a merge/copy layer in `emit_fastedge_mask_only_rowruns_nomask_from_cached_grids_in_row_spans`.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v131-exact-component-runs/20260707T213612Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_default:' --case 'v131_exact_component_runs:FASTEDGE_DIRECT_EXACT_COMPONENT_RUNS=1' --repeats 2 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v131-exact-component-runs --allow-fail`
- Result:
  - Both cases preserved 1366 detections.
  - Default wall p95s: 2.045360, 2.108335 ms; V131 wall p95s: 2.018248, 1.944303 ms.
  - Stage shape was worse despite the noisy wall result: default `emit_trace_cc_runs` p95s 0.996923, 1.089167 ms; V131 1.048373, 1.044637 ms.
  - Default `trace_publish` p95s 0.630326, 0.698919 ms; V131 0.760024, 0.714662 ms.
  - Default `trace_publish_unaccounted` p95s 0.630326, 0.698919 ms; V131 0.760024, 0.714662 ms.
- Decision:
  - Rejected. Exact component runs did not remove the hot publish work in practice and made the stage breakdown worse; no default change stayed.

## V130 - direct prechecked bitmask16 read helper

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`, building on V123.
  - Added a direct `read_bitmask16_bits_prechecked_direct(row, x0, cutoff)` helper and routed the slab row emitter's 16-bit hot reads through it instead of passing `RowThresholdBitmask16Reader` and scratch references.
  - Intended behavior is unchanged: same NEON/scalar threshold comparison and same prechecked bounds assumptions.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v130-direct-bitmask16-read/20260707T213149Z_e6f8e2257853_654c6b8651cd_d825277b623f/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v130_direct_bitmask16_read:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v130-direct-bitmask16-read --allow-fail`
- Result:
  - CM5 preserved 1366 detections.
  - Wall p95s: 1.939145, 2.107782, 1.870143 ms.
  - `emit_trace_cc_runs` p95s: 1.173239, 1.275695, 0.941983 ms.
  - `trace_publish` p95s: 0.730400, 0.882945, 0.630692 ms.
  - `decode_post` p95s: 0.295451, 0.289769, 0.291080 ms.
- Decision:
  - Rejected and reverted. The direct helper did not improve the hot row stage and made two of three repeats materially worse than V123; no V130 code stayed.

## V129 - V123 publish split retest

- Status: rejected env probe.
- Code shape:
  - Env-only probe from V123 code.
  - Retests `FASTEDGE_DIRECT_SPLIT_NUM` around default 60/100 because V128 profile showed high `trace_publish_unaccounted` on hot frames.
  - Cases compare default60 against split50, split55, split65, split70.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v129-publish-split-retest/20260707T212510Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
  - Split55 verify: `metrics/cm5-fastedge-runs-v129-split55-verify/20260707T212543Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_split60_default:' --case 'v129_split50:FASTEDGE_DIRECT_SPLIT_NUM=50' --case 'v129_split55:FASTEDGE_DIRECT_SPLIT_NUM=55' --case 'v129_split65:FASTEDGE_DIRECT_SPLIT_NUM=65' --case 'v129_split70:FASTEDGE_DIRECT_SPLIT_NUM=70' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v129-publish-split-retest --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v129_split55_verify:FASTEDGE_DIRECT_SPLIT_NUM=55' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v129-split55-verify --allow-fail`
- Result:
  - All cases preserved 1366 detections.
  - Sweep wall p95s: default60 1.770685 ms, split50 1.766103 ms, split55 1.735966 ms, split65 1.913351 ms, split70 1.798123 ms.
  - Split55 verify did not hold: wall p95s 1.896062, 1.911703, 1.725224 ms; `emit_trace_cc_runs` p95s 1.007004, 0.965277, 0.911127 ms; `trace_publish` p95s 0.641628, 0.628536, 0.568309 ms.
- Decision:
  - Rejected. Split55 looked slightly better in one sweep but did not verify; no default/env change stayed.

## V128 - V123 row-stage profile refresh

- Status: completed diagnostic.
- Code shape:
  - No detector code changes.
  - Runs promoted V123 default with row-stage profiling enabled to refresh hot counters after the specialized 16-bit run-entry push.
  - This is expected to add overhead and is not a runtime baseline.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v128-v123-row-stage-profile/20260707T212326Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v128_v123_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v128-v123-row-stage-profile --allow-fail`
- Result:
  - CM5 profile preserved 1366 detections.
  - Profiled wall p95: 1.963113 ms; this is not a non-profiled baseline.
  - Key stage p95s: `emit_trace_cc_runs` 1.109623 ms, `trace_publish` 0.830032 ms, `trace_publish_row_emit` 0.441782 ms, `trace_publish_row_label` 0.090984 ms, `trace_slab_cell_fill` 0.387047 ms, `trace_publish_unaccounted` 0.405966 ms, `trace_relabel` 0.184014 ms.
  - Work counters remain similar to V121: `trace_emit_single_bitmask16_rows` p95 14885.600, max 24032; `trace_emit_single_marker_rows` p95 0; `trace_emit_row_runs` p95 9615.150, max 14187.
  - Hot-frame publish has high unaccounted/join-ish time even when top/bottom child buckets are not enough to explain total publish time.
- Decision:
  - Completed diagnostic. Next probe should retest publish split/scheduling on V123 rather than another generic row-emitter cleanup.

## V127 - V123 slab-bitset hybrid cutoff retest

- Status: rejected env/default probe.
- Code shape:
  - Env-only probe from V123 code.
  - Retests `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` because V123 made the non-bitset slab fallback cheaper on 16-bit row-run emission.
  - Cases compare default cutoff 64 against 0, 32, 96, and 128.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v127-hybrid-cutoff-retune/20260707T211828Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
  - Hybrid128 verify: `metrics/cm5-fastedge-runs-v127-hybrid128-verify/20260707T211851Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
  - Hybrid32 verify: `metrics/cm5-fastedge-runs-v127-hybrid32-verify/20260707T211917Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
  - Hybrid32 default verify: `metrics/cm5-fastedge-runs-v127-hybrid32-default/20260707T212028Z_e6f8e2257853_90b790f5ca43_03370687a5c6/`
  - Hybrid32 default recheck: `metrics/cm5-fastedge-runs-v127-hybrid32-default-recheck/20260707T212054Z_e6f8e2257853_90b790f5ca43_03370687a5c6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_default_hybrid64:' --case 'v127_hybrid0:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --case 'v127_hybrid32:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32' --case 'v127_hybrid96:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=96' --case 'v127_hybrid128:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=128' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v127-hybrid-cutoff-retune --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v127_hybrid32_verify:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v127-hybrid32-verify --allow-fail`
- Result:
  - All cases preserved 1366 detections.
  - Sweep one-repeat wall p95s: default64 1.840226 ms, hybrid0 2.152792 ms, hybrid32 1.752275 ms, hybrid96 2.619198 ms, hybrid128 1.768439 ms.
  - Hybrid32 three-repeat env verify looked clean: wall p95s 1.768937, 1.804163, 1.768805 ms; `emit_trace_cc_runs` p95s 0.935081, 0.898728, 0.969233 ms; `trace_publish` p95s 0.636889, 0.602617, 0.608816 ms.
  - Rebuilt default-path hybrid32 verify did not hold as cleanly: wall p95s 2.067964, 1.867542, 1.817975 ms; `emit_trace_cc_runs` p95s 1.154801, 0.879723, 0.955754 ms.
  - Default-path recheck still had one row-stage high repeat: wall p95s 1.931780, 1.743466, 1.826367 ms; `emit_trace_cc_runs` p95s 1.060181, 0.913046, 0.962761 ms.
- Decision:
  - Rejected as a default and reverted to cutoff 64. Hybrid32 is promising enough to remember, but it did not hold strongly enough after rebuilding as the default path.

## V126 - specialized pending merge gap 1 for 16-bit entry push

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`, building on V123.
  - Adds a small `push_pending_component_run_entry_gap1` helper and uses it from `push_bitmask16_component_run_entries` when `merge_gap == 1`.
  - Intended behavior is unchanged for normal detector coordinates: same pending merge rule as `pending_x1.saturating_add(1) >= x0`, same labels and run ordering.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v126-gap1-bitmask16-entry-push/20260707T211601Z_e6f8e2257853_b654695ff483_477ca52cf5e8/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v126_gap1_bitmask16_entry_push:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v126-gap1-bitmask16-entry-push --allow-fail`
- Result:
  - Local `cargo fmt --check` and `cargo check -p eidos-mask` passed.
  - CM5 verify preserved 1366 detections.
  - Wall p95s: 2.068722, 1.980836, 1.978605 ms.
  - `emit_trace_cc_runs` p95s: 1.161088, 1.106590, 1.080500 ms.
  - `trace_publish` p95s: 0.736898, 0.750899, 0.729550 ms.
- Decision:
  - Rejected and reverted. The gap-1 helper preserved output but was consistently slower than V123.

## V125 - skip run mask pixel counts env probe

- Status: rejected env probe.
- Code shape:
  - Env-only probe from V123 code.
  - Tests `FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1` and `FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1` to see whether reported mask-pixel counts are dead work for the current detector path.
  - Hypothesis: the hot 16-bit row emitter still pays `count_ones()` per emitted mask; if detections do not depend on these pixel totals, skipping them could reduce `emit_trace_cc_runs`.
- CM5 artifact:
  - A/B: `metrics/cm5-fastedge-runs-v125-skip-run-mask-pixel-counts/20260707T211229Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
  - Skip-only recheck: `metrics/cm5-fastedge-runs-v125-skip-run-mask-pixel-counts-recheck/20260707T211256Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
  - Interleaved A/B: `metrics/cm5-fastedge-runs-v125-skip-counts-interleaved-ab/20260707T211326Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_default_control:' --case 'v125_skip_run_mask_pixel_counts:FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1,FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v125-skip-run-mask-pixel-counts --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v125_skip_run_mask_pixel_counts_recheck:FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1,FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v125-skip-run-mask-pixel-counts-recheck --allow-fail`
- Result:
  - All V125 cases preserved 1366 detections.
  - Initial V125 skip wall p95s: 1.781937, 1.749630, 2.159937 ms; `emit_trace_cc_runs` p95s: 0.983796, 0.940551, 1.278217 ms.
  - Skip-only recheck wall p95s: 2.046737, 1.778507, 1.745433 ms; `emit_trace_cc_runs` p95s: 1.151119, 0.907144, 0.898776 ms.
  - Interleaved A/B: skip beat default in two pairs but lost one pair badly. Skip p95s: 1.772248, 1.753138, 2.216764 ms; default p95s: 1.949847, 1.786032, 1.779288 ms.
- Decision:
  - Rejected as a default. It can improve two out of three repeats, but the p95 tail did not hold and it would also drop useful mask-pixel reporting. No default/env change stayed.

## V124 - shifted 16-bit run scanner

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`, building on V123.
  - Changes the mixed-mask loop inside `push_bitmask16_component_run_entries` from clearing bits with a constructed mask to scanning by shifting the remaining 16-bit mask and tracking an offset.
  - Intended behavior is unchanged: same runs, same pending merge helper, same pixel count and zero/full shortcuts.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v124-shifted-bitmask16-entry-scan/20260707T210940Z_e6f8e2257853_b81abcbe3cc0_8a4f06c48971/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v124_shifted_bitmask16_entry_scan:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v124-shifted-bitmask16-entry-scan --allow-fail`
- Result:
  - Local `cargo fmt --check` and `cargo check -p eidos-mask` passed.
  - CM5 verify preserved 1366 detections.
  - Wall p95s: 1.820586, 1.861301, 2.006422 ms.
  - `emit_trace_cc_runs` p95s: 0.933974, 1.048214, 1.065391 ms.
  - `trace_publish` p95s: 0.621052, 0.624944, 0.744815 ms.
- Decision:
  - Rejected and reverted. The shifted scanner preserved output but made row-stage p95 noisier than V123, especially repeat 3.

## V123 - specialized 16-bit run-entry push

- Status: promoted baseline.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`.
  - Specializes `push_bitmask16_component_run_entries` for the 16-bit hot path instead of delegating through generic `push_bitmask_component_run_entries` with `u64` bits and a runtime `bit_count`.
  - Intended behavior is unchanged: same pixel count, same optional internal gap fill, same pending merge helper, same full/zero shortcuts.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v123-specialized-bitmask16-entry-push/20260707T210650Z_e6f8e2257853_72e1cf513bed_ee045ac01721/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v123_specialized_bitmask16_entry_push:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v123-specialized-bitmask16-entry-push --allow-fail`
- Result:
  - Local `cargo fmt --check` and `cargo check -p eidos-mask` passed.
  - CM5 verify preserved 1366 detections.
  - Wall p95s: 1.750213, 1.746742, 1.855492 ms.
  - `emit_trace_cc_runs` p95s: 0.926340, 0.948487, 0.954190 ms.
  - `trace_publish` p95s: 0.602633, 0.609119, 0.647019 ms.
  - `decode_post` p95s: 0.289319, 0.283360, 0.287366 ms.
  - `final_postprocess` p95s: 0.085683, 0.083011, 0.084711 ms.
- Decision:
  - Promoted. This is a modest behavior-preserving row-stage win on the exact hot path identified by V121/V122. It does not meet the final sub-1.5ms target.

## V122 - V118 slab fill detail profile

- Status: completed diagnostic.
- Code shape:
  - No detector code changes.
  - Runs V118 default with row-stage profiling plus `FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1` to split slab cell fill into bit-read, run-push, profile, and unaccounted buckets.
  - This is expected to add overhead and is not a runtime baseline.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v122-slab-fill-detail-profile/20260707T210422Z_e6f8e2257853_df93cd0feb6d_cc790de02d6f/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v122_slab_fill_detail_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v122-slab-fill-detail-profile --allow-fail`
- Result:
  - CM5 detail profile preserved 1366 detections.
  - This run is intentionally slow due to per-inner-loop timers: profiled wall p95 5.132496 ms, `emit_trace_cc_runs` p95 4.222864 ms.
  - Detail split p95s: `trace_slab_cell_fill` 3.410421 ms, `trace_slab_bit_read` 0.520092 ms, `trace_slab_run_push` 0.462857 ms, `trace_slab_profile` 0.522483 ms, `trace_slab_cell_fill_unaccounted` 2.053767 ms, `trace_slab_scan` 0.043624 ms.
  - Interpretation: the hot path is 16-wide bitmask row work. Timer overhead inflates absolute values, but bit-read and run-push are both meaningful, and loop/control overhead dominates once every inner operation is timed.
- Decision:
  - Completed diagnostic. V123 should target the 16-bit bitmask push/read path rather than marker fallback.

## V121 - V118 row-stage profile refresh

- Status: completed diagnostic.
- Code shape:
  - No detector code changes.
  - Runs promoted V118 default with row-stage profiling enabled to refresh hot counters after `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8`.
  - This is expected to add overhead and is not a runtime baseline.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v121-v118-row-stage-profile/20260707T210246Z_e6f8e2257853_df93cd0feb6d_cc790de02d6f/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v121_v118_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v121-v118-row-stage-profile --allow-fail`
- Result:
  - CM5 profile preserved 1366 detections.
  - Profiled wall p95: 1.855230 ms; this is not a non-profiled baseline.
  - Key stage p95s: `emit_trace_cc_runs` 1.079678 ms, `trace_publish` 0.695450 ms, `trace_slab_cell_fill` 0.401853 ms, `trace_slab_scan` 0.040120 ms, `trace_relabel` 0.187122 ms, `decode_post` 0.290764 ms.
  - Work counters: `trace_emit_single_bitmask16_rows` p95 14885.600, max 24032; `trace_emit_single_marker_rows` p95 0; `trace_emit_dispatch_single_partial` p95 943.050, max 1502; `trace_emit_dispatch_pair_same` p95 468.050, max 709; `trace_emit_row_runs` p95 9615.150, max 14187.
  - Hot frames by emit are `j1`, `j2`, `cap012`, `cap001`, `j3`, `j5`, and `g5-cap006`; these are dominated by 16-wide bitmask rows and row-run volume.
- Decision:
  - Completed diagnostic. Next target should stay in row emit/publish; marker fallback is not active on hot frames.

## V120 - slab fallback row-local borrows

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`.
  - Refactors the hot loops inside `emit_threshold_active_cell_slab_run_entries` to iterate with row-local mutable borrows of `slab_rows` and `slab_pending` instead of repeatedly indexing both vectors by `row_index`.
  - Reuses the active-cell suffix in grouped reads where possible.
  - Intended behavior is unchanged: same rows, same y order, same bit reads, same pending-run merge helpers, same drain/publish path.
- CM5 artifact:
  - Verify: `metrics/cm5-fastedge-runs-v120-slab-row-local-borrows/20260707T210012Z_e6f8e2257853_9d7010018ad1_9cac8be10016/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v120_slab_row_local_borrows:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v120-slab-row-local-borrows --allow-fail`
- Result:
  - Local `cargo fmt --check` and `cargo check -p eidos-mask` passed.
  - CM5 verify preserved 1366 detections.
  - Wall p95s: 2.126255, 1.891903, 1.809409 ms.
  - `emit_trace_cc_runs` p95s: 1.188072, 0.979973, 0.929269 ms.
  - `trace_publish` p95s: 0.752004, 0.619618, 0.614682 ms.
  - `decode_post` p95s: 0.298056, 0.310287, 0.303005 ms.
- Decision:
  - Rejected and reverted. The row-local borrow shape compiled and preserved detections, but it did not reduce emit/publish p95 and repeat 1 regressed the row stage.

## V119 - finish active-cell grouping config cache

- Status: rejected code probe.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`.
  - V116 added `auto_group_max` and `group_same_cutoff` to `ThresholdActiveCellRowRunEmitConfig`, but the main row emitter, slab emitter, and slab-bitset emitter still re-read the cached env helpers locally.
  - This candidate makes `emit_threshold_active_cell_row_run_entries`, `emit_threshold_active_cell_slab_run_entries`, and `emit_threshold_active_cell_slab_bitset_run_entries` use `config.auto_group_max` and `config.group_same_cutoff`.
  - Intended behavior is unchanged because the config is built once from the same env/default values before dispatch.
- CM5 artifact:
  - Verify: `metrics/cm5-fastedge-runs-v119-finish-group-config-cache/20260707T205635Z_e6f8e2257853_aa299d16b057_18566f228311/`
  - Recheck: `metrics/cm5-fastedge-runs-v119-finish-group-config-cache-recheck/20260707T205703Z_e6f8e2257853_aa299d16b057_18566f228311/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v119_finish_group_config_cache:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v119-finish-group-config-cache --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v119_finish_group_config_cache_recheck:' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v119-finish-group-config-cache-recheck --allow-fail`
- Result:
  - Local `cargo fmt --check` and `cargo check -p eidos-mask` passed.
  - Verify preserved 1366 detections. Wall p95s: 2.231276, 1.811904, 1.791961 ms. `emit_trace_cc_runs` p95s: 1.139387, 0.935495, 1.005762 ms. `trace_publish` p95s: 0.712306, 0.592590, 0.663376 ms.
  - Recheck preserved 1366 detections. Wall p95s: 1.865152, 2.101334, 1.860588 ms.
- Decision:
  - Rejected and reverted. The patch is behavior-equivalent cleanup, but it did not produce a consistent CM5 p95 win versus V118 and had the same tail behavior. No code from V119 stays.

## V117 - V116 slab row reserve divisor sweep

- Status: rejected env probe.
- Code shape:
  - Env-only probe from V116 default code.
  - Sweeps `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV` upward from default 8 to test whether the remaining hybrid/slab row temp reserve policy is creating allocator/cache pressure.
  - This targets the reserve/clear policy in `emit_threshold_active_cell_slab_run_entries`; no run logic should change.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v117-slab-row-reserve-div/20260707T204807Z_e6f8e2257853_1b7824827434_47dfc947fa75/`
  - Div64 verify: `metrics/cm5-fastedge-runs-v117-div64-verify/20260707T204831Z_e6f8e2257853_1b7824827434_47dfc947fa75/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v116_default:' --case 'v117_div16:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=16' --case 'v117_div32:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=32' --case 'v117_div64:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=64' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v117-slab-row-reserve-div --allow-fail`
- Result:
  - Sweep preserved 1366 detections for all cases.
  - Sweep wall p95s: V116 default 1.791517 ms, div16 1.883343 ms, div32 1.825314 ms, div64 1.720603 ms.
  - Sweep `emit_trace_cc_runs` p95s: V116 default 0.995933 ms, div16 0.977751 ms, div32 0.982081 ms, div64 0.901281 ms.
  - Div64 three-repeat verify preserved 1366 but did not hold: wall p95s 2.170291, 1.819884, 2.101272 ms; `emit_trace_cc_runs` p95s 1.155781, 0.998338, 1.252842 ms.
- Decision:
  - Rejected. Div64 looked promising in one repeat but regressed/noised out in the three-repeat verify; no default/env change stayed.

## V118 - V116 active-cell grouping default 8

- Status: promoted baseline.
- Code shape:
  - Env/code-default probe from V116 default code.
  - Sweeps active-cell row-emitter grouping controls based on V114 counters: p95 hot work is mostly `trace_emit_dispatch_single_partial` and `trace_emit_dispatch_pair_same`.
  - Cases disable auto grouping, reduce auto grouping to 2, raise it to 8, and disable same-cutoff grouping.
  - Staged default change in `tools/fastedge-env/src/lib.rs`: `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8` instead of 6.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v118-row-grouping-sweep/20260707T204924Z_e6f8e2257853_1b7824827434_47dfc947fa75/`
  - Autogroup8 verify: `metrics/cm5-fastedge-runs-v118-autogroup8-verify/20260707T204950Z_e6f8e2257853_1b7824827434_47dfc947fa75/`
  - Default-path verify: `metrics/cm5-fastedge-runs-v118-autogroup8-default/20260707T205309Z_e6f8e2257853_cc0e44ffe08e_cb2f8a6a5129/`
  - Default-path recheck: `metrics/cm5-fastedge-runs-v118-autogroup8-default-recheck/20260707T205332Z_e6f8e2257853_cc0e44ffe08e_cb2f8a6a5129/`
  - Same-binary group6/group8 A/B: `metrics/cm5-fastedge-runs-v118-group6-vs-group8-ab/20260707T205346Z_e6f8e2257853_cc0e44ffe08e_cb2f8a6a5129/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v116_default:' --case 'v118_autogroup0:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=0' --case 'v118_autogroup2:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=2' --case 'v118_autogroup8:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8' --case 'v118_no_same:FASTEDGE_DIRECT_ROW_GROUP_SAME_CUTOFF=0' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v118-row-grouping-sweep --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v118_autogroup8:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v118-autogroup8-verify --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v118_autogroup8_default:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v118-autogroup8-default --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v118_group6_control:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=6' --case 'v118_group8_default:' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v118-group6-vs-group8-ab --allow-fail`
- Result:
  - Sweep preserved 1366 detections for all cases.
  - Sweep wall p95s: V116 default 1.765080 ms, autogroup0 1.844767 ms, autogroup2 1.821744 ms, autogroup8 1.746538 ms, no_same 1.857041 ms.
  - Sweep `emit_trace_cc_runs` p95s: V116 default 0.953475 ms, autogroup8 0.899808 ms.
  - Sweep `trace_publish` p95s: V116 default 0.613493 ms, autogroup8 0.557313 ms.
  - Autogroup8 three-repeat verify preserved 1366 detections.
  - Autogroup8 verify wall p95s: 1.762673, 1.768784, 1.796300 ms.
  - Autogroup8 verify `emit_trace_cc_runs` p95s: 0.935436, 0.908479, 0.967437 ms.
  - Autogroup8 verify `trace_publish` p95s: 0.619544, 0.568694, 0.628270 ms.
  - Autogroup8 verify `decode_post` p95s: 0.276581, 0.293576, 0.282987 ms.
  - Autogroup8 verify `final_postprocess` p95s: 0.094868, 0.092530, 0.085728 ms.
  - Rebuilt default-path verify preserved 1366 detections; wall p95s: 1.784632, 2.114797, 1.871008 ms; `emit_trace_cc_runs` p95s: 1.009912, 1.050556, 0.971120 ms; `trace_publish` p95s: 0.635000, 0.664480, 0.698565 ms.
  - Default-path recheck preserved 1366 detections but had noisy wall tails: 2.376591, 2.121584, 1.916679 ms.
  - Same-binary A/B preserved 1366 detections for both group 6 and group 8. Group 6 wall p95s: 1.777792, 2.278285, 1.959908 ms. Group 8 wall p95s: 1.839559, 1.767860, 1.783818 ms. Group 8 `emit_trace_cc_runs` p95s: 0.959260, 0.930281, 0.964582 ms. Group 8 `trace_publish` p95s: 0.629832, 0.609860, 0.631674 ms.
- Decision:
  - Promoted. Autogroup8 is the only V118 case with a repeatable wall/emit/publish gain and no detection loss. The first default recheck had noisy tails, but the same-binary A/B favored group 8 over group 6, so the default change stays. This does not meet the final sub-1.5ms target; it just becomes the next clean baseline for V119+.

## V116 - cache row-emitter dispatch env gates

- Status: promoted baseline.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`.
  - Adds `auto_group_max` and `group_same_cutoff` to `ThresholdActiveCellRowRunEmitConfig`, populated by `with_env_gates`.
  - `emit_threshold_active_cell_row_run_entries` now uses config fields instead of calling the cached env helpers once per emitted row.
  - Intended behavior is unchanged for the detector path because `row_emit_config` is built once before the row loop with the same env-derived values.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v116-row-emitter-gate-cache/20260707T204654Z_e6f8e2257853_1b7824827434_47dfc947fa75/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v116_row_emitter_gate_cache:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v116-row-emitter-gate-cache --allow-fail`
- Result:
  - Three-repeat CM5 verify preserved 1366 detections.
  - Wall p95s: 1.910094, 1.773945, 1.968928 ms.
  - `emit_trace_cc_runs` p95s: 1.012146, 0.936063, 1.072674 ms.
  - `trace_publish` p95s: 0.641304, 0.603489, 0.701212 ms.
  - `decode_post` p95s: 0.280483, 0.278331, 0.288162 ms.
  - `final_postprocess` p95s: 0.087887, 0.082493, 0.090836 ms.
- Decision:
  - Promoted as a small behavior-preserving cleanup. This is not target-level progress by itself, but it preserved detections and keeps row-emitter config stable outside the per-row loop.

## V115 - V113 hybrid/bitset combo sweep

- Status: rejected env probe.
- Code shape:
  - Env-only probe from V113 default code.
  - Tests whether the remaining bitset-hybrid slab path is helping or hurting after `FASTEDGE_DIRECT_SLAB_EMIT_ROWS=0`.
  - Cases compare current V113, forcing bitset for all active-cell bands (`FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0`), disabling bitset rows, and disabling both bitset rows and hybrid.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v115-hybrid-bitset-combo/20260707T204235Z_e6f8e2257853_913d32098f5b_f22bec950df6/`
  - Hybrid0 verify: `metrics/cm5-fastedge-runs-v115-hybrid0-verify/20260707T204258Z_e6f8e2257853_913d32098f5b_f22bec950df6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v113_default:' --case 'v115_hybrid0:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --case 'v115_no_bitset:FASTEDGE_DIRECT_SLAB_BITSET_ROWS=0' --case 'v115_no_bitset_hybrid0:FASTEDGE_DIRECT_SLAB_BITSET_ROWS=0,FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v115-hybrid-bitset-combo --allow-fail`
- Result:
  - Sweep preserved 1366 detections for all cases.
  - Sweep wall p95s: V113 default 1.913276 ms, hybrid0 1.811379 ms, no bitset 2.270135 ms, no bitset + hybrid0 2.078693 ms.
  - Sweep `emit_trace_cc_runs` p95s: V113 default 1.102236 ms, hybrid0 1.053779 ms, no bitset 1.252650 ms, no bitset + hybrid0 1.248345 ms.
  - Sweep `trace_publish` p95s: V113 default 0.695079 ms, hybrid0 0.716732 ms, no bitset 0.903733 ms, no bitset + hybrid0 0.840475 ms.
  - Hybrid0 three-repeat verify preserved 1366 detections.
  - Hybrid0 verify wall p95s: 1.777940, 1.987231, 1.828012 ms.
  - Hybrid0 verify `emit_trace_cc_runs` p95s: 0.962806, 1.076179, 0.943157 ms.
  - Hybrid0 verify `trace_publish` p95s: 0.602334, 0.729596, 0.591499 ms.
- Decision:
  - Rejected. Hybrid0 was comparable but not a clear wall-p95 improvement over V113; no bitset variants were worse. No default/env change stayed.

## V114 - V113 row-stage profile refresh

- Status: completed diagnostic.
- Code shape:
  - No code changes.
  - Runs promoted V113 default with row-stage profiling enabled to refresh emit/publish attribution after `FASTEDGE_DIRECT_SLAB_EMIT_ROWS=0`.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v114-row-stage-profile-refresh/20260707T204118Z_e6f8e2257853_913d32098f5b_f22bec950df6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v114_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v114-row-stage-profile-refresh --allow-fail`
- Result:
  - One-repeat CM5 diagnostic preserved 1366 detections.
  - Profiling overhead makes wall p95 2.021736 ms; this is not a runtime baseline.
  - Key p95s: `emit_trace_cc_runs` 1.136216 ms, `trace_publish` 0.780836 ms, `trace_publish_unaccounted` 0.376629 ms, `trace_publish_row_emit` 0.470819 ms, `trace_slab_cell_fill` 0.406707 ms, `trace_relabel` 0.178824 ms, `decode_post` 0.282296 ms, `final_postprocess` 0.087745 ms.
  - Despite `FASTEDGE_DIRECT_SLAB_EMIT_ROWS=0`, the profile still attributes the row-emitter hot work to `trace_slab_cell_fill`, so V115+ needs to inspect the active-cell row emitter branch rather than assuming the named slab path disappeared.
- Decision:
  - Completed diagnostic. Use V115+ to target active-cell row emit/fill and publish unaccounted.

## V112 - V110 row-stage profile refresh

- Status: completed diagnostic.
- Code shape:
  - No code changes.
  - Runs V110 with row-stage profiling enabled to refresh CC emit/publish attribution now that source snap is off.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v112-row-stage-profile-refresh/20260707T203647Z_e6f8e2257853_af81848fe578_40e9ac970ea9/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v112_profile:FASTEDGE_DIRECT_PROFILE=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v112-row-stage-profile-refresh --allow-fail`
- Result:
  - One-repeat CM5 diagnostic preserved 1366 detections.
  - Profiling overhead makes wall p95 2.375598 ms; this is not a runtime baseline.
  - Key p95s: `emit_trace_cc_runs` 1.443475 ms, `trace_publish` 1.084044 ms, `trace_publish_unaccounted` 0.672570 ms, `trace_publish_row_emit` 0.470028 ms, `trace_slab_cell_fill` 0.406575 ms, `trace_relabel` 0.192286 ms, `decode_post` 0.294516 ms, `final_postprocess` 0.091566 ms.
  - Top half is the larger row-emitter tail: `trace_publish_top_row_emit` 0.470028 ms p95 versus bottom 0.313689 ms p95.
- Decision:
  - Completed diagnostic. Use V113+ to target slab row emit/fill first; do not promote profiling overhead as a runtime default.

## V113 - V110 slab backend refresh

- Status: promoted baseline.
- Code shape:
  - Env-only probe from V110 default code, followed by default-env change in `tools/fastedge-env/src/lib.rs`.
  - Retests slab backend choices now that source snap is out of the baseline.
  - Cases disable bitset rows, force no hybrid cutoff, and disable slab emit rows to compare row-emitter backend shape.
  - `FASTEDGE_DIRECT_SLAB_EMIT_ROWS` default changed from `1` to `0` after the verify case held up.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v113-slab-backend-refresh/20260707T203738Z_e6f8e2257853_af81848fe578_40e9ac970ea9/`
  - Env override verify: `metrics/cm5-fastedge-runs-v113-no-slab-emit-verify/20260707T203803Z_e6f8e2257853_af81848fe578_40e9ac970ea9/`
  - Default verification: `metrics/cm5-fastedge-runs-v113-no-slab-emit-default/20260707T203927Z_e6f8e2257853_913d32098f5b_f22bec950df6/`
  - Default recheck: `metrics/cm5-fastedge-runs-v113-no-slab-emit-default-recheck/20260707T203944Z_e6f8e2257853_913d32098f5b_f22bec950df6/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v110_default:' --case 'v113_no_bitset:FASTEDGE_DIRECT_SLAB_BITSET_ROWS=0' --case 'v113_hybrid0:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --case 'v113_no_slab_emit:FASTEDGE_DIRECT_SLAB_EMIT_ROWS=0' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v113-slab-backend-refresh --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v113_no_slab_emit_verify:FASTEDGE_DIRECT_SLAB_EMIT_ROWS=0' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v113-no-slab-emit-verify --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v113_no_slab_emit_default:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v113-no-slab-emit-default --allow-fail`
- Result:
  - Sweep preserved 1366 detections for all cases.
  - Sweep wall p95s: V110 default 2.235305 ms, no bitset 2.196133 ms, hybrid0 2.086825 ms, no slab emit 1.858895 ms.
  - Sweep `emit_trace_cc_runs` p95s: V110 default 1.333281 ms, no bitset 1.160309 ms, hybrid0 1.107403 ms, no slab emit 1.103820 ms.
  - Sweep `trace_publish` p95s: V110 default 0.881590 ms, no bitset 0.740603 ms, hybrid0 0.713811 ms, no slab emit 0.640599 ms.
  - Env override three-repeat verify for no slab emit preserved 1366 detections.
  - Env override verify wall p95s: 1.804045, 1.821325, 1.770884 ms.
  - Env override verify `decode_post` p95s: 0.274223, 0.287055, 0.283367 ms.
  - Env override verify post p95s: 0.081456, 0.083599, 0.083196 ms.
  - Default verification preserved 1366 detections but had one noisy first-repeat wall tail: 2.268554, 1.988581, 1.751360 ms.
  - Default verification `emit_trace_cc_runs` p95s: 1.343245, 1.063544, 0.905211 ms.
  - Default verification `trace_publish` p95s: 0.892713, 0.715928, 0.613119 ms.
  - Default recheck preserved 1366 detections with wall p95s: 1.870025, 1.871654, 1.954680 ms.
  - Default recheck `emit_trace_cc_runs` p95s: 0.938479, 1.013435, 1.076431 ms.
  - Default recheck `trace_publish` p95s: 0.637722, 0.645564, 0.740457 ms.
- Decision:
  - Promoted with caveat. The default path preserved 1366 and the recheck stayed in-band, while the sweep showed lower row-publish tails with slab emit rows off. The first default verification included a noisy p95 spike, so V114+ should keep attacking emit/publish rather than treating this as target-level stable.

## V111 - V110 split-balance refresh

- Status: rejected env probe.
- Code shape:
  - Env-only probe from V110 default code.
  - Sweeps `FASTEDGE_DIRECT_SPLIT_NUM` around the promoted `60/100` two-range split while keeping `FASTEDGE_DIRECT_SPLIT_DEN=100`.
  - Hypothesis: V110 wall p95 is still dominated by `emit_trace_cc_runs`/`trace_publish`; a slightly different top/bottom split may reduce publish tail on the current baseline.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v111-split-balance-refresh/20260707T203604Z_e6f8e2257853_af81848fe578_40e9ac970ea9/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v110_split60:' --case 'v111_split50:FASTEDGE_DIRECT_SPLIT_DEN=100,FASTEDGE_DIRECT_SPLIT_NUM=50' --case 'v111_split55:FASTEDGE_DIRECT_SPLIT_DEN=100,FASTEDGE_DIRECT_SPLIT_NUM=55' --case 'v111_split65:FASTEDGE_DIRECT_SPLIT_DEN=100,FASTEDGE_DIRECT_SPLIT_NUM=65' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v111-split-balance-refresh --allow-fail`
- Result:
  - One-repeat CM5 sweep preserved 1366 detections for all cases.
  - `v110_split60`: wall p95 1.761310 ms, `decode_post` p95 0.284741 ms, post p95 0.086093 ms.
  - `v111_split50`: wall p95 1.790058 ms, `decode_post` p95 0.285596 ms, post p95 0.088897 ms.
  - `v111_split55`: wall p95 2.103482 ms, `decode_post` p95 0.278965 ms, post p95 0.092211 ms.
  - `v111_split65`: wall p95 2.103562 ms, `decode_post` p95 0.285573 ms, post p95 0.095366 ms.
- Decision:
  - Rejected. The promoted 60/100 split remained best in the sweep; no default/env change stayed.

## V110 - source quad snap off ablation

- Status: promoted baseline.
- Code shape:
  - Env-only probe from V108 code after V109 revert, followed by default-env change in `tools/fastedge-env/src/lib.rs`.
  - `FASTEDGE_LIVE_SOURCE_QUAD_SNAP` default changed from `1` to `0`.
  - Hypothesis: V108 spends ~0.024-0.025 ms p95 in `final_source_quad_snap`; disabling it should save that cost if detections and corners survive.
- CM5 artifact:
  - Env override timing: `metrics/cm5-fastedge-runs-v110-source-snap-off/20260707T203216Z_e6f8e2257853_34248dc28028_b839c35b2b91/`
  - Visual A/B: `metrics/cm5-fastedge-runs-v110-source-snap-visual/20260707T203246Z_e6f8e2257853_34248dc28028_b839c35b2b91/`
  - Default-off verification pending: `metrics/cm5-fastedge-runs-v110-source-snap-default-off/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v110_source_snap_off:FASTEDGE_LIVE_SOURCE_QUAD_SNAP=0' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v110-source-snap-off --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v110_source_snap_default_off:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v110-source-snap-default-off --allow-fail`
- Result:
  - Env override three-repeat CM5 preserved 1366 detections.
  - Env override wall p95s: 1.937150, 2.135511, 1.768209 ms.
  - Env override `decode_post` p95s: 0.303080, 0.289410, 0.289345 ms.
  - Env override `final_postprocess` p95s: 0.098329, 0.090354, 0.084239 ms.
  - Env override `final_source_quad_snap` p95s: 0.000710, 0.000614, 0.000617 ms.
  - Visual A/B one-repeat preserved 1366 for both V108 default and V110 snap-off. Snap-off wall p95 was 1.739355 ms versus 2.015908 ms in that visual run, and snap-off post p95 was 0.085333 ms versus 0.113267 ms.
  - Default-off three-repeat CM5 preserved 1366 detections.
  - Default-off wall p95s: 1.788048, 1.974466, 1.792375 ms.
  - Default-off `emit_trace_cc_runs` p95s: 0.990184, 1.036932, 0.962629 ms.
  - Default-off `trace_publish` p95s: 0.660401, 0.717736, 0.637171 ms.
  - Default-off `decode_post` p95s: 0.277205, 0.287658, 0.277974 ms.
  - Default-off `final_postprocess` p95s: 0.091916, 0.087431, 0.086083 ms.
  - Default-off `final_source_quad_snap` p95s: 0.001540, 0.001506, 0.001574 ms.
- Decision:
  - Promoted. Source snap was costing ~0.024-0.025 ms p95, did not affect 1366-count recall in the three-repeat CM5 test, and the visual A/B sheet did not show obvious corner regressions at sheet scale. CC emit/publish remains the wall-p95 limiter.

## V109 - cache row publish/profile env config

- Status: rejected code probe, reverted.
- Code shape:
  - Code probe in `crates/mask/src/labeled_rowrun_range.rs` and `crates/mask/src/row_threshold_runs.rs`.
  - Caches `fastedge_direct_online_label_config()` with `OnceLock`.
  - Caches `two_range_publish_profile_enabled()`, `threshold_active_cell_stream_profile_enabled()`, and `threshold_active_cell_emit_detail_profile_enabled()` with `OnceLock`.
  - Row generation, label strategy, merge-gap values, profile values, and detections should remain identical when env does not mutate mid-process.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v109-row-profile-env-cache/20260707T203000Z_e6f8e2257853_ecee4b53fe3a_7ed5987d7edb/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v109_row_profile_env_cache:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v109-row-profile-env-cache --allow-fail`
- Result:
  - Three-repeat CM5 verify preserved 1366 detections, but regressed wall/publish.
  - Wall p95s: 1.898718, 2.024825, 1.898895 ms.
  - `emit_trace_cc_runs` p95s: 1.053810, 1.054401, 0.984938 ms.
  - `trace_publish` p95s: 0.705718, 0.724444, 0.693193 ms.
  - `decode_post` p95s: 0.317336, 0.321221, 0.295324 ms.
  - `failed_local_filter_build` p95s: 0.135756, 0.153621, 0.124942 ms.
  - `failed_local_split_build` p95s: 0.115345, 0.133467, 0.113889 ms.
  - `final_postprocess` p95s: 0.122727, 0.123881, 0.105883 ms.
- Decision:
  - Rejected and reverted. The change kept detections but worsened the intended buckets (`emit_trace_cc_runs` and `trace_publish`) versus V108, so no V109 code stayed.

## V108 - failed-local decode/pregate env cache

- Status: promoted baseline.
- Code shape:
  - Code probe in `crates/aruco/src/live_detector_impl.rs`.
  - Hoists failed-local max variants, decode grid/min-support/outer-delta constants, and pregate settings once per failed-local block.
  - Replaces repeated helper/env calls inside edge-refine decode, split decode, transform pregate/decode, non-sequential local search, and failed-extra decode paths with cached locals.
  - Candidate generation, ordering, caps, pregate parameters, and decode parameters should remain identical when env does not mutate mid-frame.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v108-failed-local-env-cache/20260707T202709Z_e6f8e2257853_34248dc28028_b839c35b2b91/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v108_failed_local_env_cache:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v108-failed-local-env-cache --allow-fail`
- Result:
  - Three-repeat CM5 verify preserved 1366 detections.
  - Wall p95s: 1.803773, 1.952128, 1.865973 ms.
  - `emit_trace_cc_runs` p95s: 0.951834, 0.976177, 0.945549 ms.
  - `trace_publish` p95s: 0.582164, 0.631022, 0.575027 ms.
  - `decode_post` p95s: 0.307668, 0.292411, 0.312558 ms.
  - `failed_local_filter_build` p95s: 0.134487, 0.130720, 0.138229 ms.
  - `failed_local_split_build` p95s: 0.119489, 0.117068, 0.123367 ms.
  - `failed_local_decode` p95s: 0.011320, 0.011978, 0.012190 ms.
  - `final_postprocess` p95s: 0.111220, 0.109688, 0.122754 ms.
- Decision:
  - Promoted as a small behavior-preserving cleanup. Wall p95 is still dominated by CC emit/publish noise, but failed-local filter/decode overhead is lower with 1366 detections preserved.

## V107 - cache failed-local split-kind env flags

- Status: promoted baseline.
- Code shape:
  - Code probe in `crates/aruco/src/live_detector_impl.rs`.
  - Caches the six failed-local split-kind env flags once at the top of `append_failed_quad_corner_split_variants`.
  - Replaces per-source/per-segment helper calls with locals. Candidate generation, ordering, caps, pregate, and decode behavior should remain identical when env does not mutate mid-call.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v107-split-kind-env-cache/20260707T202204Z_e6f8e2257853_eba134229a8b_b6a234025cdc/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v107_split_kind_env_cache:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v107-split-kind-env-cache --allow-fail`
- Result:
  - Three-repeat CM5 verify preserved 1366 detections.
  - Wall p95s: 2.086263, 1.830611, 1.798430 ms.
  - `decode_post` p95s: 0.309887, 0.318405, 0.307935 ms.
  - `failed_local_filter_build` p95s: 0.136326, 0.139786, 0.140196 ms.
  - `failed_local_split_build` p95s: 0.119268, 0.121838, 0.124003 ms.
  - `emit_trace_cc_runs` p95s: 1.086454, 1.002400, 0.911235 ms.
  - `trace_publish` p95s: 0.810027, 0.665611, 0.598568 ms.
- Decision:
  - Promoted. This preserves detections and makes the same failed-local split candidate generation materially cheaper by avoiding repeated `std::env::var_os` calls inside the split generator. It does not solve the full wall-p95 goal because emit/publish still dominates noisy repeats.

## V106 - failed-local pregate point-exact toggle

- Status: rejected env probe, not promoted.
- Code shape:
  - No behavior changes and no code edits.
  - Env-only test of failed-local pregate point checks.
  - Cases disable exact point pregate, and optionally replace it with max-hamming 1, to see whether dictionary-point rejection is costing more than it saves in failed-local split generation.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v106-failed-local-point-pregate/20260707T202018Z_e6f8e2257853_76020d35786d_71065eb2a4de/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v98_default:' --case 'v106_failed_point_off:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_PREGATE_POINT_EXACT=0' --case 'v106_failed_point_hamming1:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_PREGATE_POINT_EXACT=0,FASTEDGE_LIVE_FAILED_QUAD_LOCAL_PREGATE_POINT_MAX_HAMMING=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v106-failed-local-point-pregate --allow-fail`
- Result:
  - One-repeat CM5 sweep:
    - `v98_default`: 1366 detections, wall p95 1.873052 ms, decode p95 0.377261 ms, `failed_local_split_build` p95 0.216911 ms.
    - `v106_failed_point_off`: 1350 detections, wall p95 1.808503 ms, decode p95 0.329073 ms, `failed_local_split_build` p95 0.091336 ms.
    - `v106_failed_point_hamming1`: 1365 detections, wall p95 1.810000 ms, decode p95 0.382463 ms, `failed_local_split_build` p95 0.229051 ms.
- Decision:
  - Rejected. Disabling exact failed-local point pregate loses required detections; hamming1 is close but still loses one detection and does not reduce decode p95.

## V105 - failed-local split kind ablation

- Status: rejected env probe, not promoted.
- Code shape:
  - No behavior changes and no code edits.
  - Env-only ablation of individual failed-local split candidate families.
  - Tests whether one split kind can be removed while keeping 1366 detections and reducing `failed_local_split_build`.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v105-failed-local-split-kind-ablation/20260707T201829Z_e6f8e2257853_76020d35786d_71065eb2a4de/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v98_default:' --case 'v105_no_parallelogram:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_PARALLELOGRAM=0' --case 'v105_no_side:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SIDE=0' --case 'v105_no_base_translate:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_BASE_TRANSLATE=0' --case 'v105_no_scaled_translate:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SCALED_TRANSLATE=0' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v105-failed-local-split-kind-ablation --allow-fail`
- Result:
  - One-repeat CM5 sweep:
    - `v98_default`: 1366 detections, wall p95 1.976669 ms, decode p95 0.362557 ms, `failed_local_split_build` p95 0.216312 ms.
    - `v105_no_parallelogram`: 1356 detections, wall p95 2.060948 ms, decode p95 0.364207 ms, `failed_local_split_build` p95 0.194898 ms.
    - `v105_no_side`: 1364 detections, wall p95 2.002529 ms, decode p95 0.364800 ms, `failed_local_split_build` p95 0.159422 ms.
    - `v105_no_base_translate`: 1360 detections, wall p95 1.818749 ms, decode p95 0.342623 ms, `failed_local_split_build` p95 0.158979 ms.
    - `v105_no_scaled_translate`: 1364 detections, wall p95 1.992599 ms, decode p95 0.373294 ms, `failed_local_split_build` p95 0.195053 ms.
- Decision:
  - Rejected. Every individual split kind ablation loses required detections, so V106 needs to make the same split family cheaper rather than remove a family outright.

## V104 - failed-local split attempt cap sweep

- Status: rejected env probe, not promoted.
- Code shape:
  - No behavior changes and no code edits.
  - Env-only sweep of `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE`.
  - Hypothesis from V103 decode profile: `failed_local_split_build` is ~0.218-0.225 ms p95 while `failed_local_decode` is only ~0.021-0.025 ms p95, so most decode-post cost is generating/rejecting split variants.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v104-failed-local-split-attempt-cap/20260707T201743Z_e6f8e2257853_76020d35786d_71065eb2a4de/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v98_default:' --case 'v104_split_attempts24:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE=24' --case 'v104_split_attempts16:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE=16' --case 'v104_split_attempts8:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE=8' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v104-failed-local-split-attempt-cap --allow-fail`
- Result:
  - One-repeat CM5 sweep:
    - `v98_default`: 1366 detections, wall p95 1.874145 ms, decode p95 0.360950 ms, `failed_local_split_build` p95 0.219049 ms.
    - `v104_split_attempts24`: 1362 detections, wall p95 1.830786 ms, decode p95 0.329336 ms, `failed_local_split_build` p95 0.153871 ms.
    - `v104_split_attempts16`: 1356 detections, wall p95 1.937569 ms, decode p95 0.307720 ms, `failed_local_split_build` p95 0.131477 ms.
    - `v104_split_attempts8`: 1349 detections, wall p95 2.213285 ms, decode p95 0.277151 ms, `failed_local_split_build` p95 0.089273 ms.
- Decision:
  - Rejected. Attempt caps reduce decode cost but lose required detections immediately, so the late split candidates are doing real recovery work.

## V103 - direct 16-bit slab OR for single partial cells

- Status: rejected code probe, reverted.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`.
  - Adds a hot helper for 16-bit slab writes and uses it in the bitset slab emitter's `span == 16` single-partial path.
  - Leaves grouped 32/48/64-bit writes on the existing generic `or_slab_bits` helper.
  - Hypothesis from V100: `trace_emit_dispatch_single_partial` p95 943.050 and `trace_emit_single_bitmask16_rows` p95 14885.600 make the single 16px path hot enough that avoiding generic `bit_count` masking/branch overhead may shave publish p95.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v103-direct-bitmask16-slab-or/20260707T201507Z_e6f8e2257853_23ea1ee977e2_1dad2076e459/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v103_direct_bitmask16_slab_or:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v103-direct-bitmask16-slab-or --allow-fail`
- Result:
  - Three-repeat CM5 verify preserved 1366 detections.
  - Wall p95s: 1.880094, 1.802421, 1.878547 ms.
  - `emit_trace_cc_runs` p95s: 1.060570, 0.950817, 0.986795 ms.
  - `trace_publish` p95s: 0.643434, 0.647373, 0.607285 ms.
- Decision:
  - Rejected and reverted. The helper specialization preserved detections but did not materially lower publish or wall p95.

## V102 - baked prechecked same-cutoff NEON unroll

- Status: rejected code probe, reverted.
- Code shape:
  - Code probe in `crates/mask/src/row_threshold_runs.rs`.
  - For the hot aarch64 `read_same_cutoff_bits_u64_prechecked` helper, call `read_same_cutoff_bits_u64_neon_aarch64_unrolled` directly instead of checking `FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS` per grouped read.
  - Leaves the generic wide reader env knob unchanged; only the prechecked slab-fill path is baked.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v102-baked-prechecked-same-cutoff-unroll/20260707T201152Z_e6f8e2257853_ab60a315696c_c15ed09a12c0/`
  - Verify: `metrics/cm5-fastedge-runs-v102-baked-prechecked-same-cutoff-unroll-verify/20260707T201212Z_e6f8e2257853_ab60a315696c_c15ed09a12c0/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v98_default:' --case 'v102_baked_same_cutoff_unroll:' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v102-baked-prechecked-same-cutoff-unroll --allow-fail`
- Result:
  - One-repeat run preserved 1366 detections, but both named cases used the same freshly baked V102 binary, so that artifact is not a true V98/V102 A/B.
  - Three-repeat V102-only verify preserved 1366 detections.
    - Wall p95s: 1.791459, 1.814520, 2.122428 ms.
    - `emit_trace_cc_runs` p95s: 0.937772, 0.937311, 1.129090 ms.
    - `trace_publish` p95s: 0.598951, 0.629546, 0.787755 ms.
- Decision:
  - Rejected and reverted. It was not stable enough to promote and did not get us close to the 1.5 ms p95 target.

## V101 - unrolled same-cutoff grouped bit reads

- Status: rejected env probe, not promoted.
- Code shape:
  - No behavior changes and no code edits.
  - Env-only test of existing `FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1` against V98.
  - Targets the same-cutoff grouped 16px NEON reader exposed by V100 (`trace_emit_dispatch_pair_same` p95 468.050; `trace_emit_single_bitmask16_rows` p95 14885.600).
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v101-unroll-same-cutoff/20260707T200923Z_e6f8e2257853_76020d35786d_71065eb2a4de/`
  - Verify: `metrics/cm5-fastedge-runs-v101-unroll-same-cutoff-verify/20260707T200944Z_e6f8e2257853_76020d35786d_71065eb2a4de/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v98_default:' --case 'v101_unroll_same_cutoff:FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v101-unroll-same-cutoff --allow-fail`
- Result:
  - One-repeat sweep held 1366 detections.
    - `v98_default`: wall p95 1.922180 ms, `emit_trace_cc_runs` p95 1.091997 ms, `trace_publish` p95 0.673413 ms.
    - `v101_unroll_same_cutoff`: wall p95 1.810882 ms, `emit_trace_cc_runs` p95 0.929380 ms, `trace_publish` p95 0.606333 ms.
  - Three-repeat verify held 1366 detections for all cases but did not hold the win:
    - `v98_default` wall p95s: 1.896771, 1.833292, 1.850691 ms; `emit_trace_cc_runs` p95s: 1.048003, 0.914355, 0.946414 ms.
    - `v101_unroll_same_cutoff` wall p95s: 2.024453, 1.817516, 1.848487 ms; `emit_trace_cc_runs` p95s: 1.096829, 0.990123, 0.969639 ms.
- Decision:
  - Rejected as env default; the win was not stable over three repeats. It remains useful evidence for V102 because the env path still pays a hot per-call branch/env-gate check.

## V100 - V98 row-stage/detail profiling refresh

- Status: diagnostic, completed.
- Code shape:
  - No behavior changes and no code edits.
  - Enables existing row-stage/detail profiling timers on the V98 path to split the opaque `trace_publish` bucket into select, row emit, row label, slab fill/read/push, and unaccounted work.
- CM5 artifact:
  - Row-stage/detail: `metrics/cm5-fastedge-runs-v100-row-stage-detail-profile/20260707T200719Z_e6f8e2257853_76020d35786d_71065eb2a4de/`
  - Slab-fill detail: `metrics/cm5-fastedge-runs-v100-slab-fill-detail-profile/20260707T200801Z_e6f8e2257853_76020d35786d_71065eb2a4de/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v100_v98_row_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v100-row-stage-detail-profile --allow-fail`
- Result:
  - Row-stage/detail run kept 1366 detections.
  - Row-stage/detail p95s: wall 2.212294 ms, `emit_trace_cc_runs` 1.211909 ms, `trace_publish` 0.898650 ms, `trace_publish_row_emit` 0.443242 ms, `trace_publish_row_label` 0.094694 ms, `trace_slab_cell_fill` 0.399704 ms, `trace_slab_scan` 0.038963 ms, `trace_relabel` 0.181532 ms.
  - Top side dominates row emit: `trace_publish_top_row_emit` p95 0.443242 ms vs bottom 0.317187 ms.
  - Work stats: `trace_emit_active_cells` p95 2070.450, `trace_emit_partial_cells` p95 1951.050, `trace_emit_dispatch_pair_same` p95 468.050, `trace_emit_dispatch_single_partial` p95 943.050, `trace_emit_single_bitmask16_rows` p95 14885.600, `trace_emit_raw_zero_masks` p95 6170.150, `trace_emit_raw_full_masks` p95 4149.750, `trace_emit_raw_mixed_masks` p95 12488.850, `trace_emit_popcnt_le4_masks` p95 3007.550.
  - Slab-fill deep timers are too expensive for wall comparison but split the inflated fill work: `trace_slab_bit_read` p95 0.515526 ms, `trace_slab_run_push` p95 0.468433 ms, `trace_slab_profile` p95 0.523562 ms, `trace_slab_cell_fill_unaccounted` p95 2.204583 ms.
- Decision:
  - Diagnostic only. The next speed probe should target active-cell slab fill / bitset row-run emission, not relabel or decode.

## V99 - post-publish relabel/bounds structure sweep

- Status: rejected env probe, not promoted.
- Code shape:
  - No behavior changes and no code edits.
  - Env-only sweep against V98 binary to isolate whether the late `emit_trace_cc_runs` tail is coming from bounds/geometry preparation after the two-range publish/join.
  - Cases:
    - `v98_default`: promoted V98 env defaults.
    - `v99_lazy_bounds`: `FASTEDGE_DIRECT_RELABEL_LAZY_BOUNDS=1`.
    - `v99_candidate_geom`: `FASTEDGE_DIRECT_CANDIDATE_GEOM_AFTER_BOUNDS=1,FASTEDGE_DIRECT_CANDIDATE_GEOM_PREFLIGHT=1`.
    - `v99_online_geom_sidecar`: `FASTEDGE_DIRECT_TWO_RANGE_ONLINE_GEOM_SIDECAR=1,FASTEDGE_DIRECT_TWO_RANGE_ONLINE_GEOM_TRUST=1`.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v99-relabel-bounds-structure/20260707T200603Z_e6f8e2257853_76020d35786d_71065eb2a4de/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v98_default:' --case 'v99_lazy_bounds:FASTEDGE_DIRECT_RELABEL_LAZY_BOUNDS=1' --case 'v99_candidate_geom:FASTEDGE_DIRECT_CANDIDATE_GEOM_AFTER_BOUNDS=1,FASTEDGE_DIRECT_CANDIDATE_GEOM_PREFLIGHT=1' --case 'v99_online_geom_sidecar:FASTEDGE_DIRECT_TWO_RANGE_ONLINE_GEOM_SIDECAR=1,FASTEDGE_DIRECT_TWO_RANGE_ONLINE_GEOM_TRUST=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v99-relabel-bounds-structure --allow-fail`
- Result:
  - One-repeat CM5 sweep:
    - `v98_default`: 1366 detections, wall p95 2.141222 ms, `emit_trace_cc_runs` p95 1.258849 ms, `trace_publish` p95 0.976015 ms, `trace_relabel` p95 0.187429 ms.
    - `v99_lazy_bounds`: 667 detections, wall p95 2.022183 ms, `emit_trace_cc_runs` p95 0.997751 ms, `trace_publish` p95 0.670185 ms, `trace_relabel` p95 0.176165 ms.
    - `v99_candidate_geom`: 1366 detections, wall p95 2.159605 ms, `emit_trace_cc_runs` p95 1.277570 ms, `trace_publish` p95 0.618515 ms, `trace_relabel` p95 0.515488 ms.
    - `v99_online_geom_sidecar`: 471 detections, wall p95 2.807485 ms, `emit_trace_cc_runs` p95 1.532114 ms, `trace_publish` p95 0.612306 ms, `trace_join` p95 0.748785 ms, `trace_relabel` p95 0.153069 ms.
- Decision:
  - Rejected. Lazy bounds and online sidecar lose many detections. Candidate geometry preserves 1366 detections but only shifts work from boundary-extrema/publish into relabel and worsens wall p95. No code changed.

## V88 - V86 emit_trace_cc_runs row/detail diagnostic

- Status: diagnostic, running.
- Code shape:
  - No behavior changes.
  - Uses current promoted V86 defaults with row-stage/detail profiling enabled to split `emit_trace_cc_runs`.
- CM5 artifact:
  - Pending: `metrics/cm5-fastedge-runs-v88-v86-emit-detail/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v88_v86_emit_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v88-v86-emit-detail --allow-fail`
- Result:
  - Pending.
- Decision:
  - Pending. Use this to decide whether the next real probe targets active-cell selection, slab fill/run push, or two-range publish overhead.

## V89 - V86 two-range split-balance sweep

- Status: candidate env probe, not promoted yet.
- Code shape:
  - No behavior changes.
  - Tests only `FASTEDGE_DIRECT_SPLIT_NUM` / `FASTEDGE_DIRECT_SPLIT_DEN` around V86 to see whether `emit_trace_cc_runs` drops when top/bottom publish work is better balanced.
- CM5 artifact:
  - Pending: `metrics/cm5-fastedge-runs-v89-split-balance/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v86_default:' --case 'v89_split50:FASTEDGE_DIRECT_SPLIT_NUM=50,FASTEDGE_DIRECT_SPLIT_DEN=100' --case 'v89_split55:FASTEDGE_DIRECT_SPLIT_NUM=55,FASTEDGE_DIRECT_SPLIT_DEN=100' --case 'v89_split65:FASTEDGE_DIRECT_SPLIT_NUM=65,FASTEDGE_DIRECT_SPLIT_DEN=100' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v89-split-balance --allow-fail`
- Result:
  - Initial one-repeat sweep held 1366 detections in all cases.
  - `v89_split55` lowered `emit_trace_cc_runs` p95 from 1.062008 ms to 0.970146 ms in the first sweep, but wall p95 remained about 2.011406 ms.
  - Fine sweep was noisy; `v89_split52` was the only fine case near default wall p95.
  - Three-repeat verify held 1366 detections in all cases, but split candidates did not consistently beat V86 wall p95. `v89_split55` had two quiet `emit_trace_cc_runs` p95s near 0.96 ms but one noisy repeat at 1.236750 ms.
- Decision:
  - Not promoted as a standalone default. Split balance is a real lever, but the win is not stable enough by itself.

## V90 - V86 row-emission backend sweep

- Status: rejected env probe, not promoted.
- Code shape:
  - No behavior changes.
  - Compares current hybrid bitset/slab emit against forced bitset, forced Vec-slab, and per-row fallback to isolate whether `emit_trace_cc_runs` is dominated by row-emission backend structure.
- CM5 artifact:
  - Pending: `metrics/cm5-fastedge-runs-v90-row-emission-backend/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v86_default:' --case 'v90_force_bitset_all:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --case 'v90_slab_vec_all:FASTEDGE_DIRECT_SLAB_BITSET_ROWS=0,FASTEDGE_DIRECT_SLAB_EMIT_ROWS=1' --case 'v90_per_row:FASTEDGE_DIRECT_SLAB_BITSET_ROWS=0,FASTEDGE_DIRECT_SLAB_EMIT_ROWS=0' --case 'v90_bitset_dirty_nonzero:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0,FASTEDGE_DIRECT_SLAB_BITSET_DIRTY_SCAN=1,FASTEDGE_DIRECT_SLAB_BITSET_NONZERO_ROWS=1,FASTEDGE_DIRECT_SLAB_BITSET_SCAN_ALL_ROWS=0' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v90-row-emission-backend --allow-fail`
- Result:
  - One-repeat sweep held 1366 detections in all cases.
  - `v86_default`: wall p95 1.934508 ms, `emit_trace_cc_runs` p95 1.019781 ms.
  - `v90_force_bitset_all`: wall p95 1.954834 ms, `emit_trace_cc_runs` p95 1.064720 ms.
  - `v90_slab_vec_all`: wall p95 2.296555 ms, `emit_trace_cc_runs` p95 1.211132 ms.
  - `v90_per_row`: wall p95 2.304840 ms, `emit_trace_cc_runs` p95 1.304401 ms.
  - `v90_bitset_dirty_nonzero`: wall p95 2.037751 ms, `emit_trace_cc_runs` p95 1.030661 ms.
- Decision:
  - Rejected. The row-emission backend shape does not hide the large p95 win; forced Vec-slab and per-row are worse, all-bitset is flat/slower.

## V91 - V86 publish-structure env retest

- Status: rejected env probe, not promoted.
- Code shape:
  - No behavior changes.
  - Retests existing publish-structure switches against V86 input shape: non-parallel nomask path, 4/8-band split paths, and bottom-label-offset behavior.
- CM5 artifact:
  - Pending: `metrics/cm5-fastedge-runs-v91-publish-structure/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v86_default:' --case 'v91_nomask_serial:FASTEDGE_DIRECT_RUNS_NOMASK_PAR=0' --case 'v91_split4:FASTEDGE_DIRECT_SPLIT_BANDS=4' --case 'v91_split8:FASTEDGE_DIRECT_SPLIT_BANDS=8' --case 'v91_no_defer_bottom:FASTEDGE_DIRECT_DEFER_BOTTOM_LABEL_OFFSET=0' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v91-publish-structure --allow-fail`
- Result:
  - One-repeat sweep:
    - `v86_default`: 1366 detections, wall p95 1.900945 ms.
    - `v91_nomask_serial`: 589 detections, wall p95 3.403949 ms.
    - `v91_split4`: 1366 detections, wall p95 2.649149 ms.
    - `v91_split8`: 0 detections, wall p95 2.290941 ms.
    - `v91_no_defer_bottom`: 1366 detections, wall p95 1.941965 ms.
- Decision:
  - Rejected. Existing publish-structure switches either lose detections or are slower on V86.

## V92 - env-gated true serial two-range publish code probe

- Status: rejected code probe, reverted.
- Code shape:
  - Adds temporary `FASTEDGE_DIRECT_TWO_RANGE_SERIAL_PUBLISH=1` gate in `TraceLabeledRowrunTwoRangePublisher::publish`.
  - The gate runs the same top and bottom range emitters sequentially inside the current two-range path, preserving all downstream join/relabel behavior.
- CM5 artifact:
  - Pending: `metrics/cm5-fastedge-runs-v92-serial-two-range-publish/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v86_default:' --case 'v92_serial_publish:FASTEDGE_DIRECT_TWO_RANGE_SERIAL_PUBLISH=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v92-serial-two-range-publish --allow-fail`
- Result:
  - One-repeat same-binary A/B:
    - `v86_default`: 1366 detections, wall p95 1.892323 ms.
    - `v92_serial_publish`: 1366 detections, wall p95 2.119241 ms.
- Decision:
  - Rejected and reverted. True serial publish caps some scheduler tails but worsens p95 overall.

## V93 - adaptive serial two-range publish by active-cell pre-count

- Status: rejected code probe, reverted.
- Code shape:
  - Adds `serial_publish` to `TraceLabeledRowrunTwoRangePublishArgs`.
  - Adds env-gated `FASTEDGE_DIRECT_TWO_RANGE_SERIAL_ACTIVE_MAX=N` in `emit_fastedge_mask_only_labeled_rowruns_nomask_parallel_from_cached_grids`.
  - When set, performs a cheap active-cell count pre-pass and runs the same two-range publish sequentially only when total active cells are `<= N`; default behavior is unchanged.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v93-adaptive-serial-publish/20260707T194849Z_e6f8e2257853_a19e155965af_c7c2f432aba2/`
  - Verify: `metrics/cm5-fastedge-runs-v93-adaptive-serial-publish-verify/20260707T194914Z_e6f8e2257853_a19e155965af_c7c2f432aba2/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v86_default:' --case 'v93_serial_active1600:FASTEDGE_DIRECT_TWO_RANGE_SERIAL_ACTIVE_MAX=1600' --case 'v93_serial_active1800:FASTEDGE_DIRECT_TWO_RANGE_SERIAL_ACTIVE_MAX=1800' --case 'v93_serial_active2000:FASTEDGE_DIRECT_TWO_RANGE_SERIAL_ACTIVE_MAX=2000' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v93-adaptive-serial-publish --allow-fail`
- Result:
  - One-repeat sweep held 1366 detections for all thresholds.
    - `v86_default`: wall p95 2.037425 ms, `emit_trace_cc_runs` p95 1.137033 ms.
    - `v93_serial_active1600`: wall p95 2.005278 ms, `emit_trace_cc_runs` p95 1.144028 ms.
    - `v93_serial_active1800`: wall p95 1.929801 ms, `emit_trace_cc_runs` p95 1.064625 ms.
    - `v93_serial_active2000`: wall p95 1.938349 ms, `emit_trace_cc_runs` p95 1.053212 ms.
  - Three-repeat verify held 1366 detections for all cases.
    - `v86_default` wall p95s: 1.930073, 2.011440, 1.943108 ms; `emit_trace_cc_runs` p95s: 1.032430, 1.065835, 0.977130 ms.
    - `v93_serial_active1800` wall p95s: 1.922624, 1.901596, 1.911566 ms; `emit_trace_cc_runs` p95s: 1.073356, 1.037295, 1.047055 ms.
    - `v93_serial_active2000` wall p95s: 1.885288, 1.976614, 1.924304 ms; `emit_trace_cc_runs` p95s: 1.021034, 1.047516, 1.026865 ms.
- Decision:
  - Rejected after V94 baked same-binary A/B failed to beat explicit V86 publish shape.
  - Adaptive serial caps publish max spikes and improves wall p95 in some noisy runs, but the active-count pre-pass makes the median emit path heavier and does not move the detector near 1.5 ms by itself.
  - Code reverted; no V93 behavior remains in the current baseline.

## V94 - split-balance plus adaptive serial publish combo

- Status: rejected env/code combo, reverted.
- Code shape:
  - Keeps the V93 env-gated adaptive serial publish code.
  - Bakes `FASTEDGE_DIRECT_SPLIT_NUM=55`, `FASTEDGE_DIRECT_SPLIT_DEN=100`, and `FASTEDGE_DIRECT_TWO_RANGE_SERIAL_ACTIVE_MAX=2000`.
  - Motivation: stabilize the two-range publish tail while keeping 1366 detections.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v94-split-adaptive-publish-combo/20260707T195021Z_e6f8e2257853_a19e155965af_c7c2f432aba2/`
  - Verify: `metrics/cm5-fastedge-runs-v94-split-adaptive-publish-combo-verify/20260707T195045Z_e6f8e2257853_a19e155965af_c7c2f432aba2/`
  - Baked vs V86 publish shape: `metrics/cm5-fastedge-runs-v94-baked-vs-v86-publish-shape/20260707T195428Z_e6f8e2257853_416395699900_5f1912a9f127/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v86_default:' --case 'v94_split55_active1800:FASTEDGE_DIRECT_SPLIT_NUM=55,FASTEDGE_DIRECT_SPLIT_DEN=100,FASTEDGE_DIRECT_TWO_RANGE_SERIAL_ACTIVE_MAX=1800' --case 'v94_split55_active2000:FASTEDGE_DIRECT_SPLIT_NUM=55,FASTEDGE_DIRECT_SPLIT_DEN=100,FASTEDGE_DIRECT_TWO_RANGE_SERIAL_ACTIVE_MAX=2000' --case 'v94_split50_active1800:FASTEDGE_DIRECT_SPLIT_NUM=50,FASTEDGE_DIRECT_SPLIT_DEN=100,FASTEDGE_DIRECT_TWO_RANGE_SERIAL_ACTIVE_MAX=1800' --case 'v94_split50_active2000:FASTEDGE_DIRECT_SPLIT_NUM=50,FASTEDGE_DIRECT_SPLIT_DEN=100,FASTEDGE_DIRECT_TWO_RANGE_SERIAL_ACTIVE_MAX=2000' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v94-split-adaptive-publish-combo --allow-fail`
- Result:
  - One-repeat combo sweep held 1366 detections in all cases.
    - `v86_default`: wall p95 2.362504 ms, `emit_trace_cc_runs` p95 1.404919 ms.
    - `v94_split55_active1800`: wall p95 1.955431 ms, `emit_trace_cc_runs` p95 1.024157 ms.
    - `v94_split55_active2000`: wall p95 1.888887 ms, `emit_trace_cc_runs` p95 0.995869 ms.
    - `v94_split50_active1800`: wall p95 1.972478 ms, `emit_trace_cc_runs` p95 0.990252 ms.
    - `v94_split50_active2000`: wall p95 2.102262 ms, `emit_trace_cc_runs` p95 1.163475 ms.
  - Three-repeat verify of `split55+active2000` held 1366 detections:
    - `v86_default` wall p95s: 2.060451, 2.012920, 2.421582 ms; `emit_trace_cc_runs` p95s: 1.112671, 1.012090, 1.343639 ms.
    - `v94_split55_active2000` wall p95s: 1.921947, 2.020785, 1.898460 ms; `emit_trace_cc_runs` p95s: 1.023143, 1.015366, 1.014591 ms.
  - Baked same-binary A/B did not confirm promotion:
    - `v94_baked_default` wall p95s: 2.164118, 1.954583, 2.016284 ms; `emit_trace_cc_runs` p95s: 0.997023, 1.036447, 1.074277 ms.
    - `v86_publish_shape` wall p95s: 1.875057, 2.005297, 2.012870 ms; `emit_trace_cc_runs` p95s: 0.996339, 1.071209, 1.104973 ms.
- Decision:
  - Rejected and reverted. The combo stabilizes publish max spikes, but the extra active-cell pre-count raises median work and baked wall p95 was not reliably better than explicit V86 publish shape.
  - Lesson: an adaptive/tail-guard can help only if the predictor is essentially free or already produced upstream; duplicating active-cell selection is too expensive.

## V95 - one-thread V86 publish-tail sanity

- Status: diagnostic, completed.
- Code shape:
  - No behavior changes.
  - Runs current V86/default behavior with `--threads 1` to determine whether two-range Rayon scheduling is responsible for the publish max/p95 tail.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v95-one-thread-publish-tail/20260707T195150Z_e6f8e2257853_a19e155965af_c7c2f432aba2/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v86_default_1t:' --repeats 1 --threads 1 --no-baseline --out metrics/cm5-fastedge-runs-v95-one-thread-publish-tail --allow-fail`
- Result:
  - `v86_default_1t`: 1366 detections, wall p95 2.179615 ms, `emit_trace_cc_runs` p95 1.270833 ms, `trace_publish` p95 0.949876 ms.
- Decision:
  - Completed diagnostic, not a candidate. One Rayon thread worsens publish/emit p95, so the fix is not simply removing two-thread parallelism.

## V96 - streaming row-run vertical support filter sweep

- Status: rejected env probe, not promoted.
- Code shape:
  - No behavior changes.
  - Tests existing `EIDOS_RUN_SUPPORT_FILTER` with streaming/slab support-filter paths in the current V86 baseline.
  - Motivation: V88 work stats show thousands of mixed/low-popcount row masks and zero support-filter drops; dropping unsupported short row runs before labeling may reduce `emit_trace_cc_runs` more directly than publish scheduling tweaks.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v96-stream-support-filter/20260707T195743Z_e6f8e2257853_65e2f6ec8e39_aae8bd89b47f/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v86_default:' --case 'v96_stream_support:EIDOS_RUN_SUPPORT_FILTER=1,FASTEDGE_DIRECT_STREAM_SUPPORT_FILTER=1' --case 'v96_slab_support:EIDOS_RUN_SUPPORT_FILTER=1,FASTEDGE_DIRECT_STREAM_SUPPORT_FILTER=1,FASTEDGE_DIRECT_SLAB_SUPPORT_FILTER=1' --case 'v96_stream_support_both:EIDOS_RUN_SUPPORT_FILTER=1,FASTEDGE_DIRECT_STREAM_SUPPORT_FILTER=1,EIDOS_RUN_SUPPORT_BOTH=1' --case 'v96_slab_support_both:EIDOS_RUN_SUPPORT_FILTER=1,FASTEDGE_DIRECT_STREAM_SUPPORT_FILTER=1,FASTEDGE_DIRECT_SLAB_SUPPORT_FILTER=1,EIDOS_RUN_SUPPORT_BOTH=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v96-stream-support-filter --allow-fail`
- Result:
  - `v86_default`: 1366 detections, wall p95 1.904267 ms, `emit_trace_cc_runs` p95 1.038425 ms.
  - `v96_stream_support`: 1367 detections, wall p95 2.107785 ms, `emit_trace_cc_runs` p95 1.188843 ms.
  - `v96_slab_support`: 1247 detections, wall p95 2.218767 ms, `emit_trace_cc_runs` p95 1.105955 ms.
  - `v96_stream_support_both`: 1362 detections, wall p95 2.093549 ms, `emit_trace_cc_runs` p95 1.219576 ms.
  - `v96_slab_support_both`: 1193 detections, wall p95 2.206964 ms, `emit_trace_cc_runs` p95 1.046612 ms.
- Decision:
  - Rejected. Existing vertical support filtering either loses detections or adds enough filter overhead to make p95 worse.

## V97 - lean active-cell grouping retest under V86

- Status: rejected env probe, not promoted.
- Code shape:
  - No behavior changes.
  - Retests lean pregrouping / wider pending-run options under the V86 mask shape.
  - Motivation: V88 detail stats show `trace_emit_group_probe_attempts=0` and many `trace_emit_single_bitmask16_rows`; grouping adjacent active cells might reduce per-cell/row bitmask dispatch if it preserves detections.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v97-lean-grouping/20260707T195832Z_e6f8e2257853_65e2f6ec8e39_aae8bd89b47f/`
  - Verify: `metrics/cm5-fastedge-runs-v97-lean-quad-verify/20260707T195855Z_e6f8e2257853_65e2f6ec8e39_aae8bd89b47f/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v86_default:' --case 'v97_pregroup:FASTEDGE_DIRECT_LEAN_PREGROUP=1' --case 'v97_pair_any:FASTEDGE_DIRECT_LEAN_PAIR_ANY_PENDING=1' --case 'v97_quad:FASTEDGE_DIRECT_LEAN_QUAD_PENDING=1' --case 'v97_pregroup_pair_any:FASTEDGE_DIRECT_LEAN_PREGROUP=1,FASTEDGE_DIRECT_LEAN_PAIR_ANY_PENDING=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v97-lean-grouping --allow-fail`
- Result:
  - One-repeat sweep:
    - `v86_default`: 1366 detections, wall p95 1.917978 ms, `emit_trace_cc_runs` p95 0.974875 ms.
    - `v97_pregroup`: 1366 detections, wall p95 1.905064 ms, `emit_trace_cc_runs` p95 1.030883 ms.
    - `v97_pair_any`: 1366 detections, wall p95 2.260693 ms, `emit_trace_cc_runs` p95 1.182503 ms.
    - `v97_quad`: 1366 detections, wall p95 1.813303 ms, `emit_trace_cc_runs` p95 0.957586 ms.
    - `v97_pregroup_pair_any`: 1355 detections, wall p95 2.536144 ms.
  - Three-repeat `v97_quad` verify held 1366 detections but did not hold the speed win:
    - `v86_default` wall p95s: 2.298037, 2.020275, 1.818994 ms; `emit_trace_cc_runs` p95s: 1.361257, 1.077630, 0.957353 ms.
    - `v97_quad` wall p95s: 1.837007, 1.971948, 2.011261 ms; `emit_trace_cc_runs` p95s: 0.964162, 1.139557, 1.048361 ms.
- Decision:
  - Rejected. Quad pending is detection-safe but not stable enough to promote; other grouping variants are slower or lose detections.

## V98 - cache row-stage env gates

- Status: promoted baseline.
- Code shape:
  - Caches stable row-stage env gates in `crates/mask/src/row_threshold_runs.rs` with `OnceLock`.
  - Targets repeated env lookups for stream label/support, slab support/bitset strategy, hybrid active-cell cutoff, and range-label apply.
  - Behavior should be unchanged within a detector process.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v98-row-env-cache/20260707T200114Z_e6f8e2257853_76020d35786d_71065eb2a4de/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v86_default:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v98-row-env-cache --allow-fail`
- Result:
  - Three-repeat CM5 run held 1366 detections:
    - `detect_wall` p95s: 2.063563, 1.807200, 1.838378 ms.
    - `emit_trace_cc_runs` p95s: 1.112044, 0.928666, 0.950703 ms.
    - `trace_publish` p95s: 0.719409, 0.569834, 0.587086 ms.
- Decision:
  - Promoted as low-risk current baseline. It is behavior-preserving, removes repeated env reads in the hot row-stage path, keeps 1366 detections, and did not regress CM5 p95.
  - Caveat: this is a cleanup/small trim, not the missing sub-0.5 ms emit solution.

## V87 - fine sweep around V86 isolated-mixed filter

- Status: rejected env probe, not promoted.
- Code shape:
  - No code changes.
  - Tests stricter selective isolated-mixed-cell settings around promoted V86 defaults.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v87-isolated-mixed-fine-sweep/20260707T193456Z_e6f8e2257853_65e2f6ec8e39_aae8bd89b47f/`
  - Verify: `metrics/cm5-fastedge-runs-v87-isolated-mixed-fine-verify/20260707T193520Z_e6f8e2257853_65e2f6ec8e39_aae8bd89b47f/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v86_baked_default:' --case 'v87_iso14_support3:EIDOS_ISOLATED_MIXED_CELL_SUPPORT_COUNT=3' --case 'v87_iso16_support2:EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE=16,EIDOS_ISOLATED_MIXED_CELL_SUPPORT_COUNT=2' --case 'v87_iso18_support2:EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE=18,EIDOS_ISOLATED_MIXED_CELL_SUPPORT_COUNT=2' --case 'v87_iso14_support2_radius1:EIDOS_ISOLATED_MIXED_CELL_RADIUS=1' --case 'v87_iso14_support2_range14:EIDOS_ISOLATED_MIXED_CELL_SUPPORT_RANGE=14' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v87-isolated-mixed-fine-sweep --allow-fail`
- Result:
  - One-repeat sweep kept 1366 detections for all tested variants.
  - `v87_iso16_support2` looked best in the sweep: `detect_wall` p95 1.833649 ms, `emit_trace_cc_runs` p95 0.959883 ms.
  - Three-repeat verify did not reproduce a stable win:
    - `v86_baked_default` `detect_wall` p95s: 1.949806, 1.910688, 2.127949 ms; `emit_trace_cc_runs` p95s: 1.079452, 1.033042, 1.136480 ms.
    - `v87_iso16_support2` `detect_wall` p95s: 2.178395, 1.923984, 2.174223 ms; `emit_trace_cc_runs` p95s: 1.184493, 1.036800, 1.170445 ms.
    - `v87_iso18_support2` `detect_wall` p95s: 2.370937, 1.956960, 1.889312 ms; `emit_trace_cc_runs` p95s: 1.295227, 1.025428, 0.988563 ms.
    - All verify runs stayed at 1366 detections.
- Decision:
  - Rejected. Stricter settings are detection-safe but not faster than V86 in stable verification; keep V86 defaults.

## V86 - selective isolated-mixed-cell filter sweep

- Status: promoted baseline.
- Code shape:
  - No code changes.
  - Tests more selective weak mixed-cell rejection through existing `EIDOS_ISOLATED_MIXED_CELL_*` knobs while leaving global `FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE=10`.
  - Motivation: V85 showed global mixed-cell rejection is too blunt; V84/V85 together point to weak mixed-cell work as the real emit-time lever.
- CM5 artifact:
  - Sweep: `metrics/cm5-fastedge-runs-v86-isolated-mixed-filter/20260707T193152Z_e6f8e2257853_998b1b2ce5f3_8f0dc359f39a/`
  - Verify: `metrics/cm5-fastedge-runs-v86-isolated-mixed-filter-verify/20260707T193219Z_e6f8e2257853_998b1b2ce5f3_8f0dc359f39a/`
  - Baked default: `metrics/cm5-fastedge-runs-v86-isolated-mixed-filter-baked/20260707T193340Z_e6f8e2257853_65e2f6ec8e39_aae8bd89b47f/`
  - Baked vs old defaults: `metrics/cm5-fastedge-runs-v86-baked-vs-oldiso/20260707T193356Z_e6f8e2257853_65e2f6ec8e39_aae8bd89b47f/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_current:' --case 'v86_iso_off:EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE=0' --case 'v86_iso14:EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE=14' --case 'v86_iso16:EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE=16' --case 'v86_iso12_support2:EIDOS_ISOLATED_MIXED_CELL_SUPPORT_COUNT=2' --case 'v86_iso14_support2:EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE=14,EIDOS_ISOLATED_MIXED_CELL_SUPPORT_COUNT=2' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v86-isolated-mixed-filter --allow-fail`
- Result:
  - One-repeat sweep:
    - `v86_iso14`: 1366 detections, `detect_wall` p95 1.884438 ms, `emit_trace_cc_runs` p95 0.977324 ms.
    - `v86_iso14_support2`: 1366 detections, `detect_wall` p95 1.916150 ms, `emit_trace_cc_runs` p95 1.001157 ms.
    - All tested selective variants held 1366 detections.
  - Three-repeat verify:
    - `v86_iso14_support2`: 1366 detections on all repeats, `detect_wall` p95s 1.960235, 1.919166, 1.865657 ms; `emit_trace_cc_runs` p95s 1.061386, 1.001416, 0.988926 ms.
  - Baked same-binary A/B against old isolated-mixed defaults:
    - `v86_baked_default`: 1366 detections, `detect_wall` p95s 1.848323, 1.984744, 1.878738 ms; `emit_trace_cc_runs` p95s 0.981982, 1.032110, 0.978488 ms.
    - `v45_old_iso`: 1366 detections, `detect_wall` p95s 2.194072, 2.166006, 2.018486 ms; `emit_trace_cc_runs` p95s 1.267351, 1.167540, 1.108993 ms.
- Decision:
  - Promoted. Baked defaults in `tools/fastedge-env/src/lib.rs`: `EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE=14`, `EIDOS_ISOLATED_MIXED_CELL_SUPPORT_RANGE=12`, `EIDOS_ISOLATED_MIXED_CELL_SUPPORT_COUNT=2`, radius unchanged at 2.

## V85 - mixed-cell min-range sweep

- Status: rejected env probe, not promoted.
- Code shape:
  - No code changes.
  - Tests `FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE=12`, `14`, and `16` against current default `10`.
  - Motivation: V84 isolated data showed `emit_ms` p95 is dominated by mixed-cell / chunk16 work (`corr ~= 0.983`), so the cleanest upstream lever is rejecting weak mixed cells before row emission.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v85-mixed-cell-min-range/20260707T193059Z_e6f8e2257853_998b1b2ce5f3_8f0dc359f39a/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_current:' --case 'v85_mixed12:FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE=12' --case 'v85_mixed14:FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE=14' --case 'v85_mixed16:FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE=16' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v85-mixed-cell-min-range --allow-fail`
- Result:
  - `v45_current`: 1366 detections, `detect_wall` p95 2.173980 ms, internal p95 2.152907 ms, `mask_prep` p95 0.424809 ms, `emit_trace_cc_runs` p95 from stage summary pending review, `decode_post` p95 0.421840 ms.
  - `v85_mixed12`: 1363 detections, `detect_wall` p95 2.058037 ms, internal p95 2.028758 ms, `mask_prep` p95 0.358773 ms.
  - `v85_mixed14`: 1361 detections, `detect_wall` p95 2.200601 ms, internal p95 2.169356 ms, `mask_prep` p95 0.382462 ms.
  - `v85_mixed16`: 1350 detections, `detect_wall` p95 2.290232 ms, internal p95 2.274055 ms, `mask_prep` p95 0.476377 ms.
- Decision:
  - Rejected. Global mixed-cell range does reduce some work but loses detections immediately; next tests must be selective, not global.

## V84 - isolated mask/CC micro-suite for emit path

- Status: completed diagnostic.
- Code shape:
  - No code changes.
  - Runs `v1_mask_bitpack` on CM5 over all 78 images to isolate rowrun CC, fused no-bitpack CC, and full detector timing from already-loaded image bytes.
  - Motivation: `emit_trace_cc_runs` remains the main target; full-detector p95 noise hides whether the row-stage emitter itself can be pushed toward ~0.5 ms.
- CM5 artifact:
  - `metrics/cm5-v84-emit-trace-cc-isolated/20260707T192833Z_e6f8e2257853_5295eb8293fd_a834270aad48/`
- Command shape:
  - `scripts/cm5-v1-mask-micro-suite.sh --case 'v84_rowrun_cc:rowrun-cc:--threshold 6 --min-range 11 --mixed-cell-min-range 10 --merge-gap 0' --case 'v84_fused_no_bitpack:direct-bitpack-fused-cc-no-bitpack:--threshold 6 --min-range 11 --mixed-cell-min-range 10 --merge-gap 0' --case 'v84_detector:v1-detector:--threshold 6 --min-range 11 --mixed-cell-min-range 10 --merge-gap 0' --warmups 5 --repeats 30 --threads 2 --out metrics/cm5-v84-emit-trace-cc-isolated`
- Result:
  - `v84_fused_no_bitpack`: `emit_ms` p95 0.984872 ms, p50 0.403130 ms; `image_in_to_data_out_ms` p95 1.179057 ms.
  - `v84_rowrun_cc`: `emit_ms` p95 0.885556 ms, `cc_label_ms` p95 0.325530 ms; `image_in_to_data_out_ms` p95 1.441390 ms.
  - `v84_detector`: `emit_ms` p95 1.038992 ms; detector external CC ingest/prebuild p95 0.466675 ms; detector total p95 0.956459 ms; `image_in_to_data_out_ms` p95 2.290646 ms.
  - Per-image fused no-bitpack `emit_ms` p95 correlates with `threshold_chunks16` and `mixed_cells` at about 0.983, with `row_runs` / `cc_run_count` at about 0.963, and with label count only about 0.517.
  - Worst fused no-bitpack emit p95 frames: `j2` 1.304741 ms, `j3` 1.146482 ms, `cap001` 1.139982 ms, `j5` 1.023537 ms.
- Decision:
  - Completed diagnostic. The next lever should reduce mixed-cell/chunk16 work before row emission or substantially rewrite that emitter; downstream CC label mechanics are not the main heat.

## V83 - cache final source-quad snap config

- Status: rejected code probe, reverted.
- Code shape:
  - Tested `FASTEDGE_LIVE_CACHE_SOURCE_QUAD_SNAP_CONFIG=1`.
  - Caches the final source-quad snap enabled/config values in `LiveFastedgeRuntimeConfig` and uses them instead of checking env inside the per-frame disabled path when the gate is enabled.
  - Intended behavior change: none when enabled; default remained the old per-frame env-read path while testing.
  - Code was removed after verification failed to show a stable p95 win.
- CM5 artifact:
  - Initial invalid same-binary/default-only run: `metrics/cm5-fastedge-runs-v83-source-snap-config-cache/20260707T192333Z_e6f8e2257853_f02647347224_19faefdffb1d/`
  - Valid A/B: `metrics/cm5-fastedge-runs-v83-source-snap-config-cache-ab/20260707T192456Z_e6f8e2257853_a53f5d49de9b_308b3752f21f/`
  - Verify: `metrics/cm5-fastedge-runs-v83-source-snap-config-cache-verify/20260707T192507Z_e6f8e2257853_a53f5d49de9b_308b3752f21f/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_current:' --case 'v83_source_snap_config_cache:FASTEDGE_LIVE_CACHE_SOURCE_QUAD_SNAP_CONFIG=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v83-source-snap-config-cache-ab --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_current:' --case 'v83_source_snap_config_cache:FASTEDGE_LIVE_CACHE_SOURCE_QUAD_SNAP_CONFIG=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v83-source-snap-config-cache-verify --allow-fail`
- Result:
  - The first run under `metrics/cm5-fastedge-runs-v83-source-snap-config-cache/` was not a valid old-vs-new comparison because both cases used the newly changed default binary with no env difference.
  - Valid A/B, one repeat:
    - `v45_current`: 1366 detections, `detect_wall` p95 1.981402 ms, internal p95 1.929835 ms, `decode_post` p95 0.393825 ms, `final_postprocess` p95 0.107509 ms.
    - `v83_source_snap_config_cache`: 1366 detections, `detect_wall` p95 1.849486 ms, internal p95 1.834877 ms, `decode_post` p95 0.364698 ms, `final_postprocess` p95 0.105755 ms.
  - Verify, three repeats:
    - `v45_current` `detect_wall` p95s: 2.007417, 2.290448, 1.955297 ms.
    - `v83_source_snap_config_cache` `detect_wall` p95s: 1.942248, 2.006093, 2.277364 ms.
    - All runs stayed at 1366 detections.
- Decision:
  - Rejected. The 3-repeat verify was mixed and noise-level; the code path was reverted.

## V82 - disable current-component boundary-extrema quads

- Status: rejected env probe, not promoted.
- Code shape:
  - No code changes.
  - Tests `FASTEDGE_APPEND_COMPONENT_BOUNDARY_EXTREMA_QUADS=0`.
  - Motivation: current ROI stage p95 is around 0.18-0.20 ms; boundary-extrema contributes roughly 0.047-0.056 ms p95 and may be redundant with hull-DP quads.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v82-no-boundary-extrema/20260707T192055Z_e6f8e2257853_998b1b2ce5f3_8f0dc359f39a/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_current:' --case 'v82_no_boundary_extrema:FASTEDGE_APPEND_COMPONENT_BOUNDARY_EXTREMA_QUADS=0' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v82-no-boundary-extrema --allow-fail`
- Result:
  - `v45_current`: 1366 detections, `detect_wall` p95 2.352797 ms, internal p95 2.337036 ms, `roi_quads` p95 0.193548 ms, `boundary_extrema` p95 0.054300 ms, `decode_post` p95 0.417622 ms.
  - `v82_no_boundary_extrema`: 1304 detections, `detect_wall` p95 2.853538 ms, internal p95 2.710854 ms, `roi_quads` p95 0.215992 ms, `boundary_extrema` p95 0.072383 ms, `decode_post` p95 0.326089 ms.
- Decision:
  - Rejected immediately. Boundary-extrema quads are needed for recall in the current detector stack; keep the default enabled.

## V81 - suppress active-cell side-output retention

- Status: rejected code probe, reverted.
- Code shape:
  - Tested `FASTEDGE_DIRECT_SKIP_ACTIVE_CELL_SIDE_OUTPUT=1`.
  - Added an env-gated row-stage publish path that avoids retaining selected active cells into the side-output vector when that vector is not needed for downstream detection.
  - Intended to leave selected cells, emitted runs, labels, row offsets, and component bounds unchanged.
  - Code was removed after verification failed to show a stable p95 win.
- CM5 artifact:
  - Probe: `metrics/cm5-fastedge-runs-v81-no-active-cell-side-output/20260707T191823Z_e6f8e2257853_10076bf46e44_75dfad0b4300/`
  - Verify: `metrics/cm5-fastedge-runs-v81-no-active-cell-side-output-verify/20260707T191843Z_e6f8e2257853_10076bf46e44_75dfad0b4300/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_current:' --case 'v81_no_active_cell_side_output:FASTEDGE_DIRECT_SKIP_ACTIVE_CELL_SIDE_OUTPUT=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v81-no-active-cell-side-output --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_current:' --case 'v81_no_active_cell_side_output:FASTEDGE_DIRECT_SKIP_ACTIVE_CELL_SIDE_OUTPUT=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v81-no-active-cell-side-output-verify --allow-fail`
- Result:
  - Probe, one repeat:
    - `v45_current`: 1366 detections, `detect_wall` p95 2.301654 ms, internal p95 2.276277 ms, `emit_trace_cc_runs` p95 1.289870 ms, `trace_publish` p95 0.909896 ms, `decode_post` p95 0.364110 ms.
    - `v81_no_active_cell_side_output`: 1366 detections, `detect_wall` p95 2.009920 ms, internal p95 1.980461 ms, `emit_trace_cc_runs` p95 1.072565 ms, `trace_publish` p95 0.710289 ms, `decode_post` p95 0.361393 ms.
  - Verify, three repeats:
    - `v45_current` `detect_wall` p95s: 2.102100, 2.147734, 1.899122 ms.
    - `v81_no_active_cell_side_output` `detect_wall` p95s: 2.009295, 2.091795, 2.115147 ms.
    - All runs stayed at 1366 detections.
    - `trace_publish` sometimes improved, but total wall p95 did not improve reliably and `final_postprocess` p95 rose slightly.
- Decision:
  - Rejected. The code path was reverted; only this version note remains.

## V80 - slab bitset hybrid cutoff refresh

- Status: rejected env probe, not promoted.
- Code shape:
  - No code changes.
  - Tests `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` around the current default (`64`) to see whether more or fewer bands should use the non-bitset slab row emitter versus the bitset slab emitter.
  - Motivation: current CM5 p95 still spends roughly 1.0 ms in `emit_trace_cc_runs` / `trace_publish`, and V76 showed non-bitset slab cell-fill work as a hot component.
- CM5 artifact:
  - `metrics/cm5-fastedge-runs-v80-hybrid-cutoff-refresh/20260707T191257Z_e6f8e2257853_998b1b2ce5f3_8f0dc359f39a/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_current:' --case 'v80_hybrid0:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --case 'v80_hybrid32:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32' --case 'v80_hybrid96:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=96' --case 'v80_hybrid128:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=128' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v80-hybrid-cutoff-refresh --allow-fail`
- Result:
  - `v45_current`: 1366 detections, `detect_wall` p95 1.898445 ms, internal p95 1.883387 ms, `emit_trace_cc_runs` p95 1.001528 ms, `trace_publish` p95 0.669155 ms, `decode_post` p95 0.368198 ms.
  - `v80_hybrid0`: 1366 detections, `detect_wall` p95 2.268393 ms, internal p95 2.253216 ms, `emit_trace_cc_runs` p95 1.292899 ms, `trace_publish` p95 0.998331 ms.
  - `v80_hybrid32`: 1366 detections, `detect_wall` p95 2.054235 ms, internal p95 2.008493 ms, `emit_trace_cc_runs` p95 1.147819 ms, `trace_publish` p95 0.846995 ms.
  - `v80_hybrid96`: 1366 detections, `detect_wall` p95 2.040674 ms, internal p95 2.013987 ms, `emit_trace_cc_runs` p95 0.975230 ms, `trace_publish` p95 0.682821 ms.
  - `v80_hybrid128`: 1366 detections, `detect_wall` p95 1.989041 ms, internal p95 1.969435 ms, `emit_trace_cc_runs` p95 1.140254 ms, `trace_publish` p95 0.799696 ms.
- Decision:
  - Rejected. The current default cutoff 64 won this one-repeat matrix; forcing more bands through bitset was clearly worse, and higher non-bitset cutoffs did not improve total p95.

## V79 - specialized span-16 bitmask run push

- Status: rejected code probe, reverted.
- Code shape:
  - Tested `FASTEDGE_DIRECT_SPECIALIZED_BITMASK16_PUSH=1`.
  - In the non-bitset slab emitter's common `span == 16` path, bypasses the generic `u64`/`bit_count` run expansion wrapper and uses a direct `u16` run expander.
  - Code was removed after verification failed to show a stable total p95 win.
- CM5 artifact:
  - Probe: `metrics/cm5-fastedge-runs-v79-specialized-bitmask16-push/20260707T190830Z_e6f8e2257853_459f1e6ed7ca_d5a32cef3d8d/`
  - Verify: `metrics/cm5-fastedge-runs-v79-specialized-bitmask16-push-verify/20260707T190841Z_e6f8e2257853_459f1e6ed7ca_d5a32cef3d8d/`
- Command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v76_default:' --case 'v79_specialized_bitmask16_push:FASTEDGE_DIRECT_SPECIALIZED_BITMASK16_PUSH=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v79-specialized-bitmask16-push --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v76_default:' --case 'v79_specialized_bitmask16_push:FASTEDGE_DIRECT_SPECIALIZED_BITMASK16_PUSH=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v79-specialized-bitmask16-push-verify --allow-fail`
- Result:
  - Probe, one repeat:
    - `v76_default`: 1366 detections, `detect_wall` p95 1.887177 ms, internal p95 1.871698 ms, `emit_trace_cc_runs` p95 1.060519 ms, `decode_post` p95 0.383753 ms.
    - `v79_specialized_bitmask16_push`: 1366 detections, `detect_wall` p95 1.840472 ms, internal p95 1.825355 ms, `emit_trace_cc_runs` p95 1.004210 ms, `decode_post` p95 0.398189 ms.
  - Verify, three repeats:
    - `v76_default` `detect_wall` p95s: 2.160165, 2.004568, 1.877901 ms.
    - `v79_specialized_bitmask16_push` `detect_wall` p95s: 2.209571, 1.903791, 1.942211 ms.
    - All runs stayed at 1366 detections.
    - `emit_trace_cc_runs` sometimes improved, but total wall p95 did not stabilize and average wall p95 was slightly worse.
- Decision:
  - Rejected. The code path was reverted; only this version note remains.

## V0 - old regular detector report

- Status: historical baseline artifact, not current code.
- Regular artifact:
  - `metrics/current/pathological_sliver_cleanup_20260702a/regular_default/`
  - `summary.csv`: 78 frames, 1366 detections.
  - `timing_stats.csv`: `detect_wall` p95 2.006 ms, p50 0.954 ms.
- Golden artifacts from the same report family:
  - `metrics/current/pathological_sliver_cleanup_20260702a/gold_default/`
  - `metrics/current/pathological_sliver_cleanup_20260702a/gold_disabled/`
- Notes:
  - This is the user-named V0/1366 report.
  - It uses the old regular detector path and old mask/CC emission shape.
  - Existing artifact timing is not the same repeat protocol as `v1_mask_bitpack`; rerun V0 before making final p95 claims against V1/V2.

## V0-clean - clean code rerun at `e6f8e2257`

- Status: preserved rerunnable baseline worktree.
- Worktree:
  - `/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/worktrees/eidos_v0_clean`
  - detached at `e6f8e225785332006124dabcbb7a54a36b4f1cfb`
- Regular CM5 artifact:
  - `/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/worktrees/eidos_v0_clean/metrics/cm5-fastedge-runs-v0-clean-pause/20260707T110754Z_e6f8e2257853_dfd3025277d0_a45ba22740b2/`
- Command:
  - `scripts/cm5-one-pass-detector-test.sh --current --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v0-clean-pause`
- Results:
  - 78 frames, 1366 detections.
  - `detect_wall` p95 2.114756 ms, p50 1.220176 ms, max 2.473203 ms.
  - `emit_trace_cc_runs` p95 1.050715 ms.
  - `trace_publish` p95 0.726030 ms.
  - `decode_post` p95 0.496081 ms.
- Notes:
  - This is the clean-code CM5 rerun, not the older archived 2.006 ms V0 report.
  - The worktree was moved out of `/tmp` per the current goal rules.
  - Use this when comparing current uncommitted changes against a preserved code snapshot.

## V1 - current V1 detector harness with default mask args

- Status: current `v1_mask_bitpack` harness baseline after restoring the fastedge env defaults.
- Code entry:
  - `crates/benches/src/bin/v1_mask_bitpack.rs`
  - mode: `v1-detector`
  - constructor: `LiveFastedgeDetector::new_v1_reviewed`
- Regular CM5 artifact:
  - `/tmp/eidos_v1_defaultenv_all78.csv`
  - 78 frames, 1370 detections.
  - p95 of per-frame p95 `image_in_to_data_out`: 2.810 ms.
- Important command shape:
  - Build:
    - `RUSTFLAGS='-C target-cpu=cortex-a76' cross build -p eidos-benches --bin v1_mask_bitpack --release --target aarch64-unknown-linux-gnu --features neon,rayon`
  - Upload:
    - copy `target/aarch64-unknown-linux-gnu/release/v1_mask_bitpack` to CM5 `/tmp/v1_mask_bitpack`.
  - Run one image:
    - `RAYON_NUM_THREADS=1 /tmp/v1_mask_bitpack --input /tmp/eidos_all78/<label>.pgm --output-dir /tmp/eidos_v1_defaultenv_all78_<label> --mode v1-detector --merge-gap 0 --warmups 5 --repeats 50`
- Notes:
  - `v1_mask_bitpack` now calls `eidos_fastedge_env::install_live_fastedge_env_defaults()`.
  - V1 restored the prepared-root/current-geometry fast path and fixed the earlier 1278-detection collapse.
  - V1 still has too much ready-for-quads work on large/hot frames.

## V2-candidate - V1 detector harness with fastedge profile mask args

- Status: candidate baseline, not final target.
- Code entry:
  - same as V1: `crates/benches/src/bin/v1_mask_bitpack.rs`, mode `v1-detector`.
- Regular CM5 artifact:
  - `/tmp/eidos_v1_profile_all78.csv`
  - 78 frames, 1366 detections.
  - p95 of per-frame p95 `image_in_to_data_out`: 2.638 ms.
  - p50 of per-frame p95 `image_in_to_data_out`: 1.104 ms.
- Important command shape:
  - Run one image:
    - `RAYON_NUM_THREADS=1 /tmp/v1_mask_bitpack --input /tmp/eidos_all78/<label>.pgm --output-dir /tmp/eidos_v1_profile_all78_<label> --mode v1-detector --merge-gap 0 --threshold 6 --min-range 11 --mixed-cell-min-range 10 --warmups 5 --repeats 50`
- Why this is notable:
  - It moves V1 back toward the fastedge live profile mask thresholds:
    - `FASTEDGE_DIRECT_THRESHOLD=6`
    - `FASTEDGE_DIRECT_MIN_RANGE=11`
    - `FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE=10`
  - It reduced the all-78 p95-of-frame-p95 from 2.810 ms to 2.638 ms while keeping detections at 1366.
  - It recovered several V1-default one-tag losses, including `j4` and `m5`.
- Caveat:
  - This is still far above the goal of sub-1.5 ms p95 over 3 CM5 trial runs.
  - The next work should compare V2-candidate against V0/golden at the ready-for-quads boundary and eliminate duplicated/avoidable prebuild or over-emission work.

## V2-regular-report - current regular detector, three CM5 one-pass trials

- Status: current regular detector report, not final target.
- Code entry:
  - `examples/eidos-detectors/detect_image.rs`
  - constructor: `LiveFastedgeDetector::new_current_reviewed`
  - runner: `scripts/cm5-one-pass-detector-test.sh`
- Regular CM5 artifact:
  - `metrics/cm5-fastedge-runs/20260707T105806Z_e6f8e2257853_ad6c72f24b40_3ed121c417e2/`
- Command:
  - `scripts/cm5-one-pass-detector-test.sh --current --repeats 3 --threads 2 --no-baseline`
- Results:
  - `current_r01`: 1366 detections, `detect_wall` p95 2.303728 ms.
  - `current_r02`: 1366 detections, `detect_wall` p95 2.204349 ms.
  - `current_r03`: 1366 detections, `detect_wall` p95 2.262082 ms.
- Stage notes:
  - `mask_prep` p95: 0.382727 / 0.389127 / 0.418541 ms.
  - `emit_trace_cc_runs` p95: 1.242432 ms in `current_r01`.
  - `trace_publish_unaccounted` p95: 0.886944 ms in `current_r01`.
  - `trace_relabel` p95: 0.185248 ms in `current_r01`.
  - `decode_post` p95: 0.428616 / 0.397454 / 0.395706 ms.
- Why this is notable:
  - It is the current authoritative regular CM5 report shape for the goal.
  - It proves detections are acceptable but timing is not.
  - The first target for optimization is the CC/run emission path, not mask prep.

## Current Comparison Artifacts

- V0-clean vs current dirty CM5 comparison:
  - `metrics/current/v0clean_v1dirty_compare_20260707/`
  - `stage_stats.csv`
  - `stage_p95_compare.csv`
  - `per_image_compare.csv`
  - `detection_count_diff.csv`
- Key finding:
  - Current dirty and V0-clean both produce 1366 detections on all 78 frames.
  - Current dirty 3-run p95 averages 2.256720 ms vs V0-clean single-run p95 2.114756 ms.
  - The regression is concentrated in `emit_trace_cc_runs` and `trace_publish`; decode and final postprocess are faster than V0-clean.
  - Worst frame regressions include `cap001`, `cap004`, `g5-cap006`, `cap009`, and `g5-cap001`.
- V0 vs V1 stage comparison:
  - `metrics/current/v0_v1_stage_compare_20260703/`
  - `stage_aggregate_compare.csv`
  - `per_image_stage_compare.csv`
  - `work_aggregate_compare.csv`
- Key finding:
  - V1 prepare got faster than V0, but V1 ready-for-quads is slower once external CC ingest/prebuild is included.
  - Hot regressions are dominated by large frames such as `j2`, `j3`, `j5`, `cap001`, and `j4`.

## V3-candidate - regular detector merge gap 1

- Status: candidate default speed baseline, not final target.
- Code change:
  - `tools/fastedge-env/src/lib.rs`
  - `FASTEDGE_DIRECT_RUN_MERGE_GAP` default changed from `5` to `1`.
- Regular CM5 artifacts:
  - Probe: `metrics/cm5-fastedge-runs-mergegap-probe/20260707T113620Z_e6f8e2257853_209b11007d9b_9752113306b1/`
  - Three-repeat verification: `metrics/cm5-fastedge-runs-mergegap1-verify/20260707T113637Z_e6f8e2257853_209b11007d9b_9752113306b1/`
  - Rebuilt default verification: `metrics/cm5-fastedge-runs-v3-mergegap1-default/20260707T113835Z_e6f8e2257853_e17f9c7bdc13_18c46c4d6de3/`
- Verification command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'merge1:FASTEDGE_DIRECT_RUN_MERGE_GAP=1' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-mergegap1-verify --no-build --no-upload --allow-fail`
- Results:
  - `merge1_r01`: 1366 detections, `detect_wall` p95 1.905655 ms.
  - `merge1_r02`: 1366 detections, `detect_wall` p95 2.072938 ms.
  - `merge1_r03`: 1366 detections, `detect_wall` p95 1.884254 ms.
  - Rebuilt default `current_r01/r02/r03`: 1366 detections each, `detect_wall` p95 1.958841 / 1.908102 / 1.930451 ms.
- Notes:
  - This is a modest p95 improvement over the current three-run report, not the final sub-1.5 ms target.
  - Follow-up split/prune probe showed failed-local split variants are required for 1366 detections; disabling `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_VARIANTS` dropped to 1339.
  - ROI frontend countgrid/hyst modes were not viable for speed in the current configuration; they kept detections but raised p95 to about 16 ms.

## V4-instrumentation - row-stage profiling split

- Status: current progress marker, not final speed target.
- Code entry:
  - `crates/mask/src/row_threshold_runs.rs`
- Code changes:
  - `FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1` now records row-stage timing without also forcing detailed per-cell emit counters.
  - Detailed emit counters now require `FASTEDGE_DIRECT_PROFILE=1` or `FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1`.
- Regular CM5 artifact:
  - `metrics/cm5-fastedge-runs-v3-rowstage-split-profile/20260707T124448Z_e6f8e2257853_9d196cbaf3fd_a16b089c0422/`
- Command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'rowstage:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --case 'rowstage_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v3-rowstage-split-profile --allow-fail`
- Results:
  - `rowstage`: 1366 detections, `detect_wall` p95 2.579593 ms.
  - `rowstage_detail`: 1366 detections, `detect_wall` p95 2.121965 ms.
  - Clean row-stage timing from `rowstage`:
    - `emit_trace_cc_runs` p95 1.317525 ms.
    - `trace_publish` p95 0.793265 ms.
    - `trace_publish_select` p95 0.050040 ms.
    - `trace_publish_row_emit` p95 0.394156 ms.
    - `trace_publish_row_label` p95 0.095007 ms.
    - `trace_publish_unaccounted` p95 0.316074 ms.
    - `trace_relabel` p95 0.190373 ms.
    - `decode_post` p95 0.381189 ms.
- Rejected probes from this pass:
  - Bit-clear micro patch preserved 1366 but did not move p95 enough; reverted.
    - Artifact: `metrics/cm5-fastedge-runs-v3-bitclear-probe/20260707T123835Z_e6f8e2257853_5a6fbf68df74_35523a045ba8/`
    - Result: 1366 detections, `detect_wall` p95 1.869234 ms, `emit_trace_cc_runs` p95 1.015818 ms.
  - Row-by-row emission was slower; not baked.
    - Artifact: `metrics/cm5-fastedge-runs-v3-row-by-row-probe/20260707T124018Z_e6f8e2257853_53ac22ca1ce8_35523a045ba8/`
    - `row_by_row`: 1366 detections, `detect_wall` p95 2.192813 ms.
    - `row_by_row_single8`: 1366 detections, `detect_wall` p95 2.031351 ms.
  - Current isolated mixed-cell strictness did not survive as a useful speed win; not baked.
    - Artifact: `metrics/cm5-fastedge-runs-v3-isolated-strict-current-probe/20260707T124124Z_e6f8e2257853_53ac22ca1ce8_35523a045ba8/`
    - `isolated_strict`: 1366 detections, `detect_wall` p95 2.047350 ms.
    - `isolated_strict_single8`: 1366 detections, `detect_wall` p95 2.012624 ms.
  - Serial top/bottom publish was slower; toggle removed and not baked.
    - Artifact: `metrics/cm5-fastedge-runs-v3-serial-publish-probe/20260707T124658Z_e6f8e2257853_e5712d1e3509_a16b089c0422/`
    - `current`: 1366 detections, `detect_wall` p95 1.894680 ms.
    - `serial_publish`: 1366 detections, `detect_wall` p95 1.937413 ms.
- Notes:
  - This version is mainly an instrumentation cleanup: it makes future row-stage profiling less misleading.
  - The clean split shows row emit is real work, but publish also has a large non-row component under profiling.
  - Serial publish did not explain that component; the next useful work is a direct publish/CC optimization, not keeping an opt-in serial path.

## V5-cleanup - slab emit env key fixed, grouping probes rejected

- Status: cleanup kept; speed candidate rejected, not promoted to a faster baseline.
- Code outcome:
  - Fixed stale env default key from `FASTEDGE_ACTIVE_CELL_SLAB_EMIT_ROWS` to `FASTEDGE_DIRECT_SLAB_EMIT_ROWS`.
  - This does not change intended default behavior because `FASTEDGE_DIRECT_SLAB_EMIT_ROWS` already defaults true in code.
  - A trial change from `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=6` to `8` was reverted after rebuilt-default CM5 verification regressed.
- Probe artifact:
  - `metrics/cm5-fastedge-runs-v4-gate-matrix/20260707T125218Z_e6f8e2257853_9d196cbaf3fd_a16b089c0422/`
- One-repeat gate results:
  - `current`: 1366 detections, `detect_wall` p95 2.135376 ms.
  - `bitset`: 1366 detections, p95 1.927678 ms.
  - `single8`: 1366 detections, p95 1.871444 ms.
  - `autogroup8`: 1366 detections, p95 1.862144 ms.
  - `no_range`: 1366 detections, p95 1.847820 ms.
  - `no_empty_skip`: 1366 detections, p95 1.881157 ms.
  - `no_slab`: 1366 detections, p95 2.223567 ms, but this case used the stale `FASTEDGE_ACTIVE_CELL_SLAB_EMIT_ROWS=0` key and should not be treated as a valid slab-off result.
- Combination probe artifact:
  - `metrics/cm5-fastedge-runs-v4-combo-matrix/20260707T125247Z_e6f8e2257853_9d196cbaf3fd_a16b089c0422/`
- Combination one-repeat results:
  - `current`: 1366 detections, p95 2.016552 ms.
  - `nr_s8`: 1366 detections, p95 2.184141 ms.
  - `nr_ag8`: 1366 detections, p95 1.876739 ms.
  - `s8_ag8`: 1366 detections, p95 1.870968 ms.
  - `nr_s8_ag8`: 1366 detections, p95 1.853934 ms.
- Three-repeat env verification artifacts:
  - Combined candidate: `metrics/cm5-fastedge-runs-v5-candidate-verify/20260707T125307Z_e6f8e2257853_9d196cbaf3fd_a16b089c0422/`
  - Individual candidates: `metrics/cm5-fastedge-runs-v5-individual-verify/20260707T125330Z_e6f8e2257853_9d196cbaf3fd_a16b089c0422/`
- Three-repeat env verification results:
  - `v5_candidate` (`no_range + single8 + autogroup8`): 1366 detections each, p95 1.882661 / 1.842687 / 1.888318 ms.
  - `no_range`: 1366 detections each, p95 1.881260 / 2.219111 / 1.844779 ms.
  - `single8`: 1366 detections each, p95 2.205830 / 2.211818 / 2.287843 ms.
  - `autogroup8`: 1366 detections each, p95 1.875234 / 1.887439 / 1.872702 ms.
- Rebuilt-default rejection artifact:
  - `metrics/cm5-fastedge-runs-v5-autogroup8-default/20260707T125449Z_e6f8e2257853_8334903cee1e_f4f8596af743/`
- Rebuilt-default rejection result:
  - Baked `autogroup8` default: 1366 detections each, p95 2.130021 / 2.211059 / 1.922168 ms.
- Corrected slab-off artifact:
  - `metrics/cm5-fastedge-runs-v5-slab-key-verify/20260707T125633Z_e6f8e2257853_ec794aa4ab22_f4f8596af743/`
- Corrected slab-off result:
  - `current`: 1366 detections, p95 1.878286 ms.
  - `no_slab_correct` (`FASTEDGE_DIRECT_SLAB_EMIT_ROWS=0`): 1366 detections, p95 2.131515 ms.
- Notes:
  - Existing gates can produce low one-repeat numbers, but the only stable-looking gate (`autogroup8`) did not survive rebuilt-default verification.
  - Slab row emission is confirmed useful; disabling the real gate is slower.
  - Do not promote `single8`, `no_range`, or `autogroup8` without stronger CM5 evidence.

## V6-candidate - slab gray row precheck

- Status: candidate kept for now, not final speed target.
- Code entry:
  - `crates/mask/src/row_threshold_runs.rs`
- Code changes:
  - `emit_threshold_active_cell_slab_run_entries` now validates the slab gray row range once before the active-cell row loops.
  - The hot row loops use a small `slab_gray_row` helper after that precheck instead of repeating the full per-row error path inside each active-cell by row iteration.
- Regular CM5 artifact:
  - `metrics/cm5-fastedge-runs-v6-slab-row-precheck/20260707T130019Z_e6f8e2257853_d2fdeaf9b66f_8ea74395c5b3/`
- Results:
  - `current_r01`: 1366 detections, `detect_wall` p95 1.850055 ms, `emit_trace_cc_runs` p95 0.950079 ms, `trace_publish` p95 0.628436 ms.
  - `current_r02`: 1366 detections, `detect_wall` p95 1.999947 ms, `emit_trace_cc_runs` p95 1.039779 ms, `trace_publish` p95 0.722965 ms.
  - `current_r03`: 1366 detections, `detect_wall` p95 1.903609 ms, `emit_trace_cc_runs` p95 1.117142 ms, `trace_publish` p95 0.675510 ms.
- Rejected follow-up:
  - Hoisting row-base increments and span-mode checks inside the same slab emitter was tested and reverted because it regressed wall timing.
  - Artifact: `metrics/cm5-fastedge-runs-v6-slab-hoist/20260707T130304Z_e6f8e2257853_707a6afb374b_e20f24403f66/`
  - Result: 1366 detections each, `detect_wall` p95 1.879589 / 2.185447 / 2.002420 ms.
- Notes:
  - V6 is not enough for the sub-1.5 ms target.
  - It keeps the proven slab branch and avoids row-major streaming, because corrected slab-off testing in V5 was slower.

## Rejected V7 probe - stack pending state for slab rows

- Status: rejected and reverted.
- Tested code:
  - `emit_threshold_active_cell_slab_run_entries` used stack-backed pending run state for small slabs instead of clearing/resizing `slab_pending`.
- Regular CM5 artifact:
  - `metrics/cm5-fastedge-runs-v7-slab-stack-pending/20260707T130658Z_e6f8e2257853_a43821f07e91_88b673407b2c/`
- Results:
  - `current_r01`: 1366 detections, `detect_wall` p95 1.912876 ms.
  - `current_r02`: 1366 detections, `detect_wall` p95 1.835722 ms.
  - `current_r03`: 1366 detections, `detect_wall` p95 2.094740 ms.
- Notes:
  - The third run regressed relative to V6; this is not a stable speed win.
  - Do not reintroduce stack pending without stronger evidence or a broader redesign of slab row storage.

## Rejected V7 diagnostics - row-stage hot frames and split-band rejection

- Status: diagnostic only, no promoted code.
- Row-stage artifact:
  - `metrics/cm5-fastedge-runs-v6-rowstage-hotframes/20260707T131048Z_e6f8e2257853_d2fdeaf9b66f_8ea74395c5b3/`
- Row-stage result:
  - 1366 detections, `detect_wall` p95 1.882807 ms.
  - `emit_trace_cc_runs` p95 1.025751 ms.
  - `trace_publish` p95 0.659411 ms.
  - `trace_publish_row_emit` p95 0.407213 ms.
  - `trace_publish_row_label` p95 0.095735 ms.
  - `trace_publish_unaccounted` p95 0.063797 ms.
- Hot-frame finding:
  - Repeated hot frames are mostly `j1`, `j2`, `cap001`, `j3`, and `j5`.
  - The repeated cost is row emit/publish, not row label.
  - Example hot frame `j2`: `emit_trace_cc_runs` about 1.388 ms, `row_emit` about 0.491 ms, `row_label` about 0.147 ms.
- Split-band probe artifact:
  - `metrics/cm5-fastedge-runs-v7-splitband-probe/20260707T131134Z_e6f8e2257853_d2fdeaf9b66f_8ea74395c5b3/`
- Split-band results:
  - `current`: 1366 detections, `detect_wall` p95 1.824747 ms.
  - `split4`: 1366 detections, p95 2.574187 ms.
  - `split8`: 0 detections, p95 2.264801 ms.
- Notes:
  - Increasing split bands is not the path forward in this configuration.
  - The next useful optimization should reduce row emit work inside the current two-range slab publisher, especially on `j1`/`j2`-class frames.

## V7-candidate - prechecked slab row reads and full-mask run fast path

- Status: current kept candidate, not final speed target.
- Worktree:
  - `/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/worktrees/eidos_v7_prechecked_row_reads`
- Code entry:
  - `crates/mask/src/row_threshold_runs.rs`
- Code changes:
  - Added full-mask fast paths in `push_bitmask_component_runs` and `push_bitmask_component_run_entries`, so full bitmasks emit one pending run directly instead of going through the generic bit-scan loop.
  - Added prechecked slab-only bit readers for AArch64:
    - `read_bitmask16_bits_prechecked`
    - `read_same_cutoff_bits_u64_prechecked`
  - Wired those helpers into both slab emitters for already bounds-checked 16-wide single partial cells and same-cutoff grouped cells.
- Supporting analysis:
  - Emit detail probe showed the hot path was dominated by partial active-cell row emission:
    - `trace_emit_dispatch_single_partial`: 39824 total dispatches, max 1529 per frame.
    - `trace_emit_dispatch_pair_same`: 16469 total dispatches, max 709 per frame.
    - `trace_emit_raw_full_masks`: 144109 total masks.
    - `trace_emit_raw_mixed_masks`: 529950 total masks.
- Probe artifacts:
  - Bitset shape rejection:
    - `metrics/cm5-fastedge-runs-v7-bitset-shape-probe/20260707T131624Z_e6f8e2257853_d2fdeaf9b66f_8ea74395c5b3/`
  - Bitset row-stage rejection:
    - `metrics/cm5-fastedge-runs-v7-bitset-rowstage-probe/20260707T131652Z_e6f8e2257853_d2fdeaf9b66f_8ea74395c5b3/`
  - Emit detail:
    - `metrics/cm5-fastedge-runs-v7-emit-detail-probe/20260707T131750Z_e6f8e2257853_d2fdeaf9b66f_8ea74395c5b3/`
  - Prechecked row-stage probe:
    - `metrics/cm5-fastedge-runs-v7-prechecked-row-probe/20260707T132127Z_e6f8e2257853_3fc909974c24_12b0f67c3973/`
  - Three-run verification:
    - `metrics/cm5-fastedge-runs-v7-prechecked-row-verify/20260707T132254Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Results:
  - Local:
    - `cargo fmt --check` passed.
    - `cargo check -p eidos-examples --bin eidos_detect_image --features csv,neon,rayon` passed.
  - CM5 row-stage probe:
    - 1366 detections.
    - `detect_wall` p95 2.172434 ms, noisy.
    - `trace_publish_row_emit` p95 0.347951 ms.
    - `trace_publish_row_label` p95 0.092507 ms.
  - CM5 three-run verification:
    - `current_r01`: 1366 detections, `detect_wall` p95 1.847202 ms.
    - `current_r02`: 1366 detections, `detect_wall` p95 1.815137 ms.
    - `current_r03`: 1366 detections, `detect_wall` p95 1.908493 ms.
- Rejected alternatives in this pass:
  - Forced all-bitset scan preserved 1366 but did not reduce profiled row emit:
    - `current_row` row emit p95 0.377216 ms.
    - `bitset_all_scan_row` row emit p95 0.450583 ms.
  - Dirty and nonzero bitset scans were slower in the one-repeat shape probe.
- Notes:
  - V7 is a modest row-emitter cleanup, not the final sub-1.5 ms target.
  - The next target should still be the hot `j1`/`j2`/`cap001` class emit/publish work, or a clean upstream reduction in active cells/run fragmentation.

## Rejected V8 probe - skip run mask pixel counts

- Status: rejected, not baked.
- Probe artifacts:
  - One-repeat matrix:
    - `metrics/cm5-fastedge-runs-v8-skip-pixel-count-probe/20260707T132430Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
  - Three-run verification:
    - `metrics/cm5-fastedge-runs-v8-skip-pixel-count-verify/20260707T132445Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Tested setting:
  - `FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1`
- Results:
  - One-repeat probe looked promising:
    - `v7_current`: 1366 detections, `detect_wall` p95 2.176482 ms.
    - `v7_skip_counts`: 1366 detections, p95 1.991363 ms.
  - Three-run verification did not hold:
    - `skip_counts_r01`: 1366 detections, p95 2.104627 ms.
    - `skip_counts_r02`: 1366 detections, p95 2.136567 ms.
    - `skip_counts_r03`: 1366 detections, p95 1.884908 ms.
- Notes:
  - The setting did not produce a stable wall-time win over V7.
  - Keep it off by default unless a later code-path change makes mask pixel counting newly expensive.

## Rejected V8 probe - same-cutoff unroll plus single8 bitmask

- Status: rejected/unstable, not baked.
- Probe artifacts:
  - One-repeat matrix:
    - `metrics/cm5-fastedge-runs-v8-hot-gate-matrix/20260707T132611Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
  - Three-run verification:
    - `metrics/cm5-fastedge-runs-v8-unroll-single8-verify/20260707T132635Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Tested settings:
  - `FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1`
  - `FASTEDGE_DIRECT_SINGLE8_BITMASK=1`
- Results:
  - One-repeat matrix:
    - `v7_current`: 1366 detections, `detect_wall` p95 2.027907 ms.
    - `unroll_same`: 1366 detections, p95 2.187467 ms.
    - `single8`: 1366 detections, p95 2.163518 ms.
    - `unroll_single8`: 1366 detections, p95 1.734283 ms.
  - Three-run verification of the combo did not hold:
    - `unroll_single8_r01`: 1366 detections, p95 1.794676 ms.
    - `unroll_single8_r02`: 1366 detections, p95 1.814133 ms.
    - `unroll_single8_r03`: 1366 detections, p95 2.212082 ms.
- Notes:
  - The combo can reduce `emit_trace_cc_runs` and `trace_publish` in good runs, but it still produced a worse spike than V7 verification.
  - Do not bake these gates without a stronger stabilizing change.

## Rejected V8 probe - failed-local split output cap

- Status: rejected/unstable, not baked.
- Probe artifacts:
  - Split gate matrix:
    - `metrics/cm5-fastedge-runs-v8-split-gate-matrix/20260707T132836Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
  - Split output cap verification:
    - `metrics/cm5-fastedge-runs-v8-split-output4-verify/20260707T132855Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
  - Combined unroll/single8/split4 probe:
    - `metrics/cm5-fastedge-runs-v8-combo-unroll-single8-split4-probe/20260707T132922Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Tested settings:
  - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SIDE=0`
  - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SCALED_TRANSLATE=0`
  - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE=24`
  - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE=16`
  - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_OUTPUT_PER_SOURCE=4`
- Results:
  - Disabling split side or scaled-translate lost detections.
  - Lowering split attempts lost detections.
  - `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_OUTPUT_PER_SOURCE=4` preserved 1366 in the matrix and had p95 1.811818 ms, but three-run verification did not hold:
    - `split_output4_r01`: 1366 detections, p95 1.774581 ms.
    - `split_output4_r02`: 1366 detections, p95 2.117828 ms.
    - `split_output4_r03`: 1366 detections, p95 3.150030 ms.
  - Combining split output cap with unroll/single8 preserved 1366 but was slower than the same-run V7 current:
    - `v7_current`: p95 1.785865 ms.
    - `combo_unroll_single8_split4`: p95 1.934211 ms.
- Notes:
  - The split output cap can reduce failed-local variant work, but it did not stabilize wall-time p95.
  - The bad verification spike was in `emit_trace_cc_runs`/`trace_publish`, not failed-local split build, so this gate is not enough by itself.

## Rejected V8 code probe - specialized 16-bit bitmask run emitter

- Status: rejected and reverted.
- Tested code:
  - Specialized `push_bitmask16_component_runs` and `push_bitmask16_component_run_entries` to avoid routing 16-bit masks through the generic u64 bit-run emitter.
- Probe artifacts:
  - One-repeat probe:
    - `metrics/cm5-fastedge-runs-v8-bitmask16-specialized-probe/20260707T133124Z_e6f8e2257853_3d5fb2777ac5_f8a909e90223/`
  - Three-run verification:
    - `metrics/cm5-fastedge-runs-v8-bitmask16-specialized-verify/20260707T133134Z_e6f8e2257853_3d5fb2777ac5_f8a909e90223/`
- Results:
  - One-repeat probe:
    - 1366 detections, `detect_wall` p95 1.780780 ms.
  - Three-run verification did not hold:
    - `current_r01`: 1366 detections, p95 2.183261 ms.
    - `current_r02`: 1366 detections, p95 1.803319 ms.
    - `current_r03`: 1366 detections, p95 2.126598 ms.
- Notes:
  - This did not beat V7 stability and was reverted.
  - The generic u64 emitter with V7 full-mask fast path remains the current path.

## Rejected V8 probe - trace task count two with dynamic assignment off

- Status: rejected/unstable, not baked.
- Probe artifacts:
  - Scheduling matrix:
    - `metrics/cm5-fastedge-runs-v8-trace-schedule-matrix/20260707T133403Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
  - Env verification:
    - `metrics/cm5-fastedge-runs-v8-trace-tasks2-nodynamic-verify/20260707T133424Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
  - Baked-default verification:
    - `metrics/cm5-fastedge-runs-v8-trace-tasks2-nodynamic-default/20260707T133535Z_e6f8e2257853_609fc602758c_d0e77d19b097/`
- Tested settings:
  - `FASTEDGE_LIVE_PARALLEL_TRACE_TASKS=2`
  - `FASTEDGE_LIVE_TRACE_DYNAMIC_ASSIGN=0`
- Results:
  - Env verification looked promising:
    - `tasks2_no_dynamic_r01`: 1366 detections, p95 1.812555 ms.
    - `tasks2_no_dynamic_r02`: 1366 detections, p95 1.804734 ms.
    - `tasks2_no_dynamic_r03`: 1366 detections, p95 1.832428 ms.
  - Baked-default verification did not hold:
    - `current_r01`: 1366 detections, p95 2.188553 ms.
    - `current_r02`: 1366 detections, p95 1.854700 ms.
    - `current_r03`: 1366 detections, p95 1.802463 ms.
- Notes:
  - The first baked run was worse than V7, so the default change was reverted.
  - Trace scheduling remains a suspect for p95 spikes, but these two defaults are not enough.

## Rejected V8 probe - one Rayon thread

- Status: rejected/too slow, not baked.
- Probe artifact:
  - `metrics/cm5-fastedge-runs-v8-one-thread-verify/20260707T133740Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Command:
  - `scripts/cm5-one-pass-detector-test.sh --current --repeats 3 --threads 1 --no-baseline --out metrics/cm5-fastedge-runs-v8-one-thread-verify --allow-fail`
- Results:
  - `current_r01`: 1366 detections, `detect_wall` p95 2.207072 ms.
  - `current_r02`: 1366 detections, `detect_wall` p95 2.101429 ms.
  - `current_r03`: 1366 detections, `detect_wall` p95 2.300332 ms.
- Stage notes:
  - `emit_trace_cc_runs` p95: 1.274064 / 1.218916 / 1.347454 ms.
  - `trace_publish` p95: 0.945326 / 0.902241 / 0.983244 ms.
  - `decode_post` p95: 0.402714 / 0.378402 / 0.401734 ms.
- Notes:
  - One thread removes some scheduling complexity but makes the trace emit/publish bottleneck worse.
  - Keep the goal path on max two threads for now; do not promote one-thread as V8.

## V8 diagnostics - trace emit attribution

- Status: diagnostic only, not a promoted speed version.
- Artifact:
  - `metrics/cm5-fastedge-runs-v8-detail-attribution/20260707T134055Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v7_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v8-detail-attribution --allow-fail`
- Results:
  - `v7_detail`: 1366 detections, `detect_wall` p95 1.883185 ms.
  - `emit_trace_cc_runs` p95 1.035531 ms.
  - `trace_publish` p95 0.670648 ms.
  - `trace_publish_row_emit` p95 0.397914 ms.
  - `trace_publish_row_label` p95 0.095263 ms.
  - `trace_publish_unaccounted` p95 0.075280 ms, but max 3.346205 ms.
- Work-shape findings:
  - `trace_support_filter_dropped_runs`: p95 0, max 0.
  - `trace_emit_partial_cells`: p95 1952.200, max 2399.
  - `trace_emit_raw_mixed_masks`: p95 12500.050, max 17025.
  - `trace_emit_row_runs`: p95 9618.800, max 14251.
  - `trace_emit_dispatch_pair_same`: p95 469.050, max 709.
  - `trace_emit_dispatch_single_partial`: p95 957.950, max 1529.
- Notes:
  - This confirms the regular hot path is partial-cell mask reads plus row-run fanout.
  - Support filtering is not dropping anything in this profile, so it is not an obvious output-preserving pruning win.

## Rejected V8 probe - disable streamed row labels

- Status: rejected/too slow, not baked.
- Artifact:
  - `metrics/cm5-fastedge-runs-v8-label-boundary-probe/20260707T134131Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v7_current:' --case 'no_stream_label:FASTEDGE_DIRECT_STREAM_LABEL_ROWS=0' --case 'rowstage:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --case 'no_stream_label_rowstage:FASTEDGE_DIRECT_STREAM_LABEL_ROWS=0,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v8-label-boundary-probe --allow-fail`
- Results:
  - `v7_current`: 1366 detections, p95 1.930216 ms.
  - `no_stream_label`: 1366 detections, p95 2.091939 ms.
  - `rowstage`: 1366 detections, p95 1.873568 ms.
  - `no_stream_label_rowstage`: 1366 detections, p95 2.034220 ms.
- Notes:
  - Separating row emission from row labeling is slower in this CM5 probe.
  - Keep `FASTEDGE_DIRECT_STREAM_LABEL_ROWS=1`.

## Rejected V8 probe - upstream active-cell pruning knobs

- Status: rejected/unstable or detection-changing, not baked.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v8-upstream-prune-matrix/20260707T134310Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Verification artifact:
  - `metrics/cm5-fastedge-runs-v8-mixed-radius1-verify/20260707T134333Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Matrix results:
  - `v7_current`: 1366 detections, p95 2.073830 ms.
  - `mixed_support2`: 1366 detections, p95 2.127287 ms.
  - `mixed_r1`: 1366 detections, p95 1.838680 ms.
  - `mixed_min13`: 1366 detections, p95 1.881553 ms.
  - `mixed_cell_range11`: 1364 detections, p95 1.925632 ms.
  - `min_dark1`: 1371 detections, p95 2.062313 ms.
  - `min_dark2`: 1371 detections, p95 2.133439 ms.
- Three-run verification of `EIDOS_ISOLATED_MIXED_CELL_RADIUS=1`:
  - `mixed_r1_r01`: 1366 detections, p95 2.109466 ms.
  - `mixed_r1_r02`: 1366 detections, p95 2.076227 ms.
  - `mixed_r1_r03`: 1366 detections, p95 1.831777 ms.
- Notes:
  - Radius 1 looked better in the one-repeat matrix but did not survive verification.
  - `FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE=11` lost detections, so it is not acceptable.
  - Minimum-dark gates changed detections and did not help p95.

## Rejected V8 code probe - merge-gap-1 pending specialization

- Status: rejected and reverted.
- Tested code:
  - Added a specialized `merge_gap == 1 && !fill_run_gaps` pending-run path in the slab row emitter.
  - The probe preserved output semantics in local checks and CM5 detection counts but did not improve stable p95.
- Probe artifact:
  - `metrics/cm5-fastedge-runs-v8-gap1-pending-probe/20260707T134632Z_e6f8e2257853_0772a53a7cbd_48e1aa5e14dc/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v8-gap1-pending-verify/20260707T134646Z_e6f8e2257853_0772a53a7cbd_48e1aa5e14dc/`
- Results:
  - One-repeat probe: 1366 detections, p95 1.806955 ms.
  - `current_r01`: 1366 detections, p95 1.803398 ms.
  - `current_r02`: 1366 detections, p95 2.113022 ms.
  - `current_r03`: 1366 detections, p95 1.823447 ms.
- Notes:
  - The second verification run regressed past V7 stability, mainly in `emit_trace_cc_runs`/`trace_publish`.
  - The code change was reverted; keep V7 generic pending logic.

## Rejected V8 probe - trace split balance

- Status: rejected/unstable, not baked.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v8-split-balance-matrix/20260707T134903Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Verification artifacts:
  - `metrics/cm5-fastedge-runs-v8-split50-verify/20260707T134920Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
  - `metrics/cm5-fastedge-runs-v8-split55-verify/20260707T134937Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Matrix results:
  - `v7_current`: 1366 detections, p95 1.946047 ms.
  - `split50`: 1366 detections, p95 1.746943 ms.
  - `split55`: 1366 detections, p95 1.802162 ms.
  - `split65`: 1366 detections, p95 1.872788 ms.
  - `split3of8`: 1366 detections, p95 1.840128 ms.
  - `split4of8`: 1366 detections, p95 1.915026 ms.
  - `auto_split`: 1366 detections, p95 2.084393 ms.
- Three-run verification:
  - `split50`: 1366 detections each, p95 1.810521 / 1.968714 / 1.778621 ms.
  - `split55`: 1366 detections each, p95 1.795679 / 1.976729 / 2.484427 ms.
- Notes:
  - Manual split balancing can improve a single run, but it did not improve stable three-run p95 versus V7.
  - Keep default split at 60/100 for now.

## Rejected V8 code probe - cache fastedge rowrun config

- Status: rejected and reverted.
- Tested code:
  - Cached `fastedge_direct_rowrun_config()` with `OnceLock` behind the existing `FASTEDGE_DIRECT_LEAN_CACHE_ENV` behavior.
- Probe artifact:
  - `metrics/cm5-fastedge-runs-v8-rowrun-config-cache-probe/20260707T135134Z_e6f8e2257853_8047f58ecf7d_a04488b62af4/`
- Results:
  - 1366 detections, `detect_wall` p95 1.984433 ms.
- Notes:
  - The cache did not produce a useful speed result.
  - The code change was reverted.

## Rejected V8 probe - fill tiny run gaps

- Status: rejected/too slow, not baked.
- Artifact:
  - `metrics/cm5-fastedge-runs-v8-fill-gaps-matrix/20260707T135503Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Results:
  - `v7_current`: 1366 detections, p95 1.771571 ms.
  - `fill_gaps`: 1366 detections, p95 2.114709 ms.
  - `fill_gaps_ag8`: 1366 detections, p95 2.139178 ms.
  - `fill_gaps_split50`: 1366 detections, p95 2.117541 ms.
- Notes:
  - Filling internal one-pixel gaps preserved detections but made emit/publish slower.
  - Keep `FASTEDGE_DIRECT_FILL_RUN_GAPS` off.

## Rejected V8 probe - stream support filtering

- Status: rejected/detection loss, not baked.
- Artifact:
  - `metrics/cm5-fastedge-runs-v8-support-filter-matrix/20260707T135534Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Results:
  - `v7_current`: 1366 detections, p95 1.825953 ms.
  - `support_default`: 1247 detections, p95 2.091294 ms.
  - `support_len2`: 1245 detections, p95 2.061568 ms.
  - `support_keep6`: 1247 detections, p95 2.097101 ms.
  - `support_both`: 1193 detections, p95 2.014157 ms.
- Notes:
  - Vertical/run support filtering prunes real tag evidence in this dataset.
  - Do not use it for the regular default path.

## Rejected V8 probe - active-scope cells and row spans

- Status: rejected/unstable, not baked.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v8-active-scope-matrix/20260707T135630Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Verification artifact:
  - `metrics/cm5-fastedge-runs-v8-active-scope-verify/20260707T135646Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Matrix results:
  - `v7_current`: 1366 detections, p95 1.903430 ms.
  - `active_scope`: 1366 detections, p95 1.786497 ms.
  - `active_scope_pad1`: 1366 detections, p95 1.891158 ms.
  - `active_scope_comp`: 1366 detections, p95 1.856935 ms.
  - `row_spans`: 1367 detections, p95 3.846404 ms.
- Three-run verification of `FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS=1`:
  - `active_scope_r01`: 1366 detections, p95 2.880635 ms.
  - `active_scope_r02`: 1366 detections, p95 1.809532 ms.
  - `active_scope_r03`: 1366 detections, p95 1.980026 ms.
- Notes:
  - Active scoping can improve one-repeat timing but produced large emit/publish spikes in verification.
  - Row spans changed detections and was much slower.

## Rejected V8 code probe - same-cutoff grouped 8-cell reader

- Status: rejected and reverted.
- Tested code:
  - Extended the generic grouped active-cell reader to detect same-cutoff groups and use the same-cutoff AArch64 wide reader instead of the existing grouped 8-wide reader.
- Probe artifact:
  - `metrics/cm5-fastedge-runs-v8-same-cutoff-8group-probe/20260707T140034Z_e6f8e2257853_9fce3fa94fbc_540506fe436c/`
- Results:
  - 1366 detections.
  - `detect_wall` p95 2.106486 ms, p50 1.058963 ms, max 3.609407 ms.
- Notes:
  - This preserved detections but was slower than the current V7 three-run baseline.
  - The code change was reverted; keep V7 as the current promoted baseline.

## Rejected V9 probe - decode helper/source snap matrix

- Status: rejected/unstable, not baked.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v9-decode-helper-matrix/20260707T140514Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Source-snap verification artifact:
  - `metrics/cm5-fastedge-runs-v9-no-source-snap-verify/20260707T140537Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Matrix results:
  - `v7_current`: 1366 detections, p95 1.848962 ms.
  - `no_failed_local`: 1332 detections, p95 1.741086 ms.
  - `no_failed_split`: 1339 detections, p95 1.736085 ms.
  - `split_cap2`: 1356 detections, p95 1.780242 ms.
  - `split_cap4`: 1362 detections, p95 1.819809 ms.
  - `no_source_snap`: 1366 detections, p95 1.768347 ms.
- Three-run verification of `FASTEDGE_LIVE_SOURCE_QUAD_SNAP=0`:
  - `v9_no_source_snap_r01`: 1366 detections, p95 2.151887 ms.
  - `v9_no_source_snap_r02`: 1366 detections, p95 1.827878 ms.
  - `v9_no_source_snap_r03`: 1366 detections, p95 1.789309 ms.
- Notes:
  - Disabling failed-local work is faster but loses real detections, so it is not acceptable.
  - Disabling source quad snap preserved detections but did not beat V7 stable p95 over three CM5 runs.
  - Keep source quad snap enabled in the promoted baseline for now.

## Rejected V10 code probe - label diagnostic aggregation off

- Status: rejected and reverted.
- Tested code:
  - Gated `same_candidate_rows`, `same_hit_rows`, and `same_hit_runs` accumulation in the streaming row label path behind row-stage profiling.
  - Intended to remove production-only diagnostic counter aggregation without changing runs, labels, quads, or detections.
- Probe artifact:
  - `metrics/cm5-fastedge-runs-v10-label-diag-off-probe/20260707T140824Z_e6f8e2257853_c61cbc102851_94c15b311819/`
- Verification artifact:
  - `metrics/cm5-fastedge-runs-v10-label-diag-off-verify/20260707T140842Z_e6f8e2257853_c61cbc102851_94c15b311819/`
- Results:
  - One-repeat probe: 1366 detections, p95 1.844340 ms.
  - Three-run verification:
    - `current_r01`: 1366 detections, p95 1.807959 ms.
    - `current_r02`: 1366 detections, p95 1.968834 ms.
    - `current_r03`: 1366 detections, p95 1.958501 ms.
- Notes:
  - The code preserved detections but did not improve stable p95 versus V7.
  - The code change was reverted; keep label diagnostic aggregation unchanged for now.

## Rejected V11 code probe - mask-side env gate caching

- Status: rejected and reverted.
- Tested code:
  - Cached mask-side streaming env helpers in `crates/mask/src/row_threshold_runs.rs` with `OnceLock`.
  - Verified first that the CM5 runner launches a fresh detector process per case, so this would not break per-case A/B overrides.
- Probe artifact:
  - `metrics/cm5-fastedge-runs-v11-mask-env-cache-probe/20260707T141140Z_e6f8e2257853_924be58a9f5b_92bf6a5f1775/`
- Results:
  - 1366 detections.
  - `detect_wall` p95 1.986712 ms, p50 1.190379 ms, max 3.390278 ms.
- Notes:
  - This did not improve the V7 tail and was worse than the V7 three-run baseline.
  - The code change was reverted.

## Rejected V12 probe - row publish structural matrix

- Status: rejected/unstable, not baked.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v12-row-publish-structural-matrix/20260707T141432Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Verification artifacts:
  - `metrics/cm5-fastedge-runs-v12-slab-bitset-hybrid128-verify/20260707T141457Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
  - `metrics/cm5-fastedge-runs-v12-auto-group8-verify/20260707T141513Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Matrix results:
  - `v7_current`: 1366 detections, p95 2.016805 ms.
  - `no_label_range`: 1366 detections, p95 1.947318 ms.
  - `no_reuse_identical`: 1366 detections, p95 1.813730 ms.
  - `auto_group8`: 1366 detections, p95 1.801759 ms.
  - `auto_group2`: 1366 detections, p95 1.814452 ms.
  - `slab_bitset`: 1366 detections, p95 2.162751 ms.
  - `slab_bitset_hybrid128`: 1366 detections, p95 1.777307 ms.
- Three-run verification:
  - `slab_bitset_hybrid128`: 1366 detections each, p95 1.829219 / 2.112378 / 1.864497 ms.
  - `auto_group8`: 1366 detections each, p95 1.994379 / 1.869828 / 1.792852 ms.
- Notes:
  - Structural row emit/publish knobs can improve a noisy one-repeat matrix while preserving detections, but neither candidate beat V7 stability over three CM5 runs.
  - Keep `FASTEDGE_DIRECT_SLAB_BITSET_ROWS=0` and `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=6` in the promoted baseline.

## Rejected V13 probe - combined row publish plus source-snap-off paths

- Status: rejected/unstable, not baked.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v13-combo-row-post-matrix/20260707T141724Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Verification artifacts:
  - `metrics/cm5-fastedge-runs-v13-no-snap-bitset128-verify/20260707T141751Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
  - `metrics/cm5-fastedge-runs-v13-no-snap-no-reuse-verify/20260707T141807Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Matrix results:
  - `v7_current`: 1366 detections, p95 2.145717 ms.
  - `no_snap_group8`: 1366 detections, p95 1.966835 ms.
  - `no_snap_bitset128`: 1366 detections, p95 1.750525 ms.
  - `no_snap_group8_bitset128`: 1366 detections, p95 1.927637 ms.
  - `no_snap_no_reuse`: 1366 detections, p95 1.801620 ms.
- Three-run verification:
  - `no_snap_bitset128`: 1366 detections each, p95 1.812923 / 2.181934 / 1.828379 ms.
  - `no_snap_no_reuse`: 1366 detections each, p95 1.776200 / 1.798629 / 2.146577 ms.
- Notes:
  - Combining source-snap-off with row publish knobs reduced `final_postprocess`/decode-side timing, but the same `trace_publish` tail spikes remained.
  - Keep the promoted baseline unchanged.

## Rejected V14 code probe - serial two-range publish

- Status: rejected and reverted.
- Diagnostic artifact:
  - `metrics/cm5-fastedge-runs-v14-rowstage-publish-diagnostic/20260707T141933Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Code probe artifact:
  - `metrics/cm5-fastedge-runs-v14-serial-publish-matrix/20260707T142127Z_e6f8e2257853_a3d781e75682_48740a62b8f9/`
- Diagnostic finding:
  - Row-stage profiling reproduced multi-ms `trace_publish` spikes.
  - Spike frames had small measured top/bottom row work but huge `trace_publish_unaccounted`.
  - Examples:
    - `m3`: publish 3.099 ms, top 0.211 ms, bottom 0.194 ms, unaccounted 2.887 ms.
    - `cap015`: publish 4.130 ms, top 0.353 ms, bottom 0.234 ms, unaccounted 3.777 ms.
    - `cap021`: publish 3.876 ms, top 0.303 ms, bottom 0.327 ms, unaccounted 3.549 ms.
  - This points to `rayon::join` wait/scheduling tail inside two-range publish, not pixel/run emission itself.
- Tested code:
  - Added opt-in `FASTEDGE_DIRECT_TWO_RANGE_PUBLISH_SERIAL=1` to run top and bottom publish halves sequentially while leaving the rest of the detector on Rayon/2 threads.
- Matrix results:
  - `v7_current`: 1366 detections, p95 1.778715 ms.
  - `serial_publish`: 1366 detections, p95 2.062160 ms.
  - `serial_publish_no_snap`: 1366 detections, p95 1.983493 ms.
- Notes:
  - Full publish serialization removed the suspected scheduling shape but slowed heavy frames too much.
  - The code change was reverted.
  - Next useful direction is an adaptive publish scheduling policy or Rayon placement fix, not blanket serial publish.

## Rejected V15 code probe - two-range publish scheduling

- Status: rejected and reverted.
- Artifact:
  - `metrics/cm5-fastedge-runs-v15-publish-schedule-matrix/20260707T142625Z_e6f8e2257853_57bf7b88b6db_f2869e574f46/`
- Tested code:
  - `FASTEDGE_DIRECT_TWO_RANGE_PUBLISH_FLIP_JOIN=1`: reverse the `rayon::join` closure order.
  - `FASTEDGE_DIRECT_TWO_RANGE_PUBLISH_SCOPE_TOP=1`: spawn bottom publish work and run top publish work on the caller thread.
  - `FASTEDGE_DIRECT_TWO_RANGE_PUBLISH_SCOPE_TOP=1,FASTEDGE_LIVE_SOURCE_QUAD_SNAP=0`: same scheduler probe plus source-snap-off to check whether postprocess savings combine cleanly.
- Matrix results:
  - `v7_current`: 1366 detections, p95 1.803490 ms.
  - `v15_flip_join`: 1366 detections, p95 1.928967 ms.
  - `v15_scope_top`: 1366 detections, p95 1.798411 ms.
  - `v15_scope_top_no_snap`: 1366 detections, p95 1.771758 ms, max 2.383945 ms.
- Stage notes:
  - `v15_scope_top` moved `trace_publish` p95 from 0.614357 ms to 0.598865 ms, but total p95 moved only about 5 us.
  - `v15_scope_top_no_snap` moved `trace_publish` p95 to 0.583300 ms and `final_postprocess` p95 to 0.085761 ms, but the one-repeat max worsened and prior source-snap-off verification was unstable.
- Notes:
  - Publish scheduling placement is real but too small to promote.
  - The code change was reverted.
  - The next bigger target is the decode fallback construction cost, especially `failed_local_filter_build` and `failed_local_split_build`, which together cost about 0.45 ms p95 in this artifact.

## Rejected V16 env probe - failed-local split family pruning

- Status: rejected; no code changes.
- Artifact:
  - `metrics/cm5-fastedge-runs-v16-decode-fallback-split-kind-matrix/20260707T142912Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Why tested:
  - V15/V7 summary showed 5,692 failed-local split pregate attempts, 5,618 rejects, 74 accepted split variants, and 58 detections added by failed-local overall.
  - The expensive split kinds were base-translate and scaled-translate, but they might be saving real edge/partial tags.
- Matrix results:
  - `v7_current`: 1366 detections, p95 1.831236 ms.
  - `v16_no_base_translate`: 1360 detections, p95 1.839730 ms.
  - `v16_no_scaled_translate`: 1364 detections, p95 1.753324 ms.
  - `v16_no_translates`: 1351 detections, p95 1.824221 ms.
  - `v16_no_side`: 1364 detections, p95 1.993905 ms.
  - `v16_para_only`: 1349 detections, p95 1.813177 ms.
  - `v16_attempts24`: 1362 detections, p95 1.794628 ms.
  - `v16_output3`: 1365 detections, p95 1.970735 ms.
- Notes:
  - Every pruning/cap variant lost detections, including the one-tag loss from `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_OUTPUT_PER_SOURCE=3`.
  - Split families are expensive, but they are saving real tags in the current baseline.
  - Next target is making failed-local pregate/build cheaper while preserving the same split families.

## Rejected V17 env probe - failed-local pregate mode

- Status: rejected; no code changes.
- Artifact:
  - `metrics/cm5-fastedge-runs-v17-failed-local-pregate-mode-matrix/20260707T143033Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Matrix results:
  - `v7_current`: 1366 detections, p95 1.997352 ms.
  - `v17_no_point`: 1350 detections, p95 1.800079 ms.
  - `v17_point_hamming0`: 1366 detections, p95 1.789692 ms.
  - `v17_point_hamming1`: 1365 detections, p95 1.795451 ms.
  - `v17_delta18`: 1365 detections, p95 2.120124 ms.
  - `v17_range20`: 1365 detections, p95 1.806438 ms.
  - `v17_range20_delta18`: 1365 detections, p95 1.873606 ms.
- Stage notes:
  - `v17_no_point` cut `failed_local_filter_build` p95 from 0.232276 ms to 0.106742 ms and `failed_local_split_build` p95 from 0.217469 ms to 0.091183 ms, but lost 16 detections.
  - `v17_point_hamming0` preserved 1366 detections but did not reduce failed-local build cost; its lower total p95 came mostly from unrelated CC/publish run noise.
- Notes:
  - Point pregate is the expensive part of failed-local build.
  - Simply removing point pregate is not acceptable because the existing 96-variant cap fills with lower-quality candidates.
  - Next target is cheaper pregate plus cap/order changes that recover detections without restoring the full point-sort cost.

## Rejected V18 env probe - no-point pregate with higher failed-local caps

- Status: rejected; no code changes.
- Artifact:
  - `metrics/cm5-fastedge-runs-v18-cheap-pregate-cap-matrix/20260707T143134Z_e6f8e2257853_4eb8b0e56349_6db931c3b4b4/`
- Matrix results:
  - `v7_current`: 1366 detections, p95 1.801545 ms.
  - `v18_no_point_max160`: 1350 detections, p95 1.827748 ms.
  - `v18_no_point_max192`: 1350 detections, p95 1.780872 ms.
  - `v18_no_point_max256`: 1350 detections, p95 2.155084 ms.
  - `v18_no_point_output3_max192`: 1347 detections, p95 1.851875 ms.
  - `v18_no_point_output4_max192`: 1349 detections, p95 2.369336 ms.
- Notes:
  - Raising the failed-local variant cap does not recover the 16 detections lost by disabling exact point pregate.
  - Exact point pregate is required for quality, not merely cap ordering.
  - Next target is preserving the same exact point pregate semantics while making rejects cheaper, for example by checking cheaper contrast/delta gates before the exact dictionary sort.

## Rejected V19 code probe - failed-local delta-before-point pregate

- Status: rejected and reverted.
- Artifact:
  - `metrics/cm5-fastedge-runs-v19-delta-before-point-matrix/20260707T143422Z_e6f8e2257853_fa4214cc87b9_c55244b0f738/`
- Tested code:
  - Added `FASTEDGE_PREDECODE_PREGATE_DELTA_BEFORE_POINT=1` to run the existing contrast/delta gate before exact point dictionary matching.
  - Semantics were intended to be identical because range, point, and delta all still had to pass.
- Matrix results:
  - `v7_current`: 1366 detections, p95 1.906908 ms.
  - `v19_delta_before_point`: 1366 detections, p95 2.176216 ms.
- Stage notes:
  - `failed_local_filter_build` p95 barely moved: 0.249302 ms to 0.242901 ms.
  - `failed_local_split_build` p95 barely moved: 0.230142 ms to 0.227819 ms.
  - Total p95 regressed because the extra border/delta work did not avoid enough exact point work.
- Notes:
  - Current point-before-delta order is better for this dataset.
  - The code change was reverted.

## Rejected V20 env probe - two-range online geometry sidecar

- Status: rejected; no code changes.
- Artifact:
  - `metrics/cm5-fastedge-runs-v20-online-geom-sidecar-matrix/20260707T143731Z_e6f8e2257853_37c76c316068_d7ee0699db91/`
- Matrix results:
  - `v7_current`: 1366 detections, p95 1.966366 ms.
  - `v20_sidecar`: 1366 detections, p95 2.677458 ms.
  - `v20_sidecar_trust`: 473 detections, p95 2.760864 ms.
  - `v20_sidecar_trust_profile`: 473 detections, p95 2.775011 ms.
- Notes:
  - Building the online geometry sidecar without trusting it only adds overhead.
  - Trusting the sidecar breaks detection output badly in the current stack.
  - Do not use this sidecar path as the regular/golden baseline.

## Rejected V21 env probe - four/eight band CC publish

- Status: rejected; no code changes.
- Artifact:
  - `metrics/cm5-fastedge-runs-v21-band-publish-matrix/20260707T143844Z_e6f8e2257853_37c76c316068_d7ee0699db91/`
- Matrix results:
  - `v7_current`: 1366 detections, p95 2.055329 ms.
  - `v21_split4`: 1366 detections, p95 2.463460 ms.
  - `v21_split8`: 0 detections, p95 2.153313 ms.
  - `v21_split4_auto`: 1366 detections, p95 2.953028 ms.
  - `v21_split8_auto`: 0 detections, p95 2.406446 ms.
- Notes:
  - Four-band publish preserves detections but is slower.
  - Eight-band publish breaks the downstream output in this stack.
  - Keep the promoted baseline at two bands.

## Rejected V22 code probe - grouped exact failed-local pregate

- Status: rejected and reverted.
- Artifact:
  - `metrics/cm5-fastedge-runs-v22-grouped-exact-pregate-probe/20260707T144125Z_e6f8e2257853_30141a891f84_630e418aae02/`
- Tested code:
  - Replaced the exact point pregate payload sorter with a grouped-intensity implementation that grouped equal luma values into bitmasks before threshold sweeping.
  - Added an internal equivalence test against the previous exact sorter over tie-heavy and pseudo-random 16-byte payloads.
- Local checks:
  - `cargo test -p eidos-aruco grouped_exact_point_pregate_matches_reference --features neon,rayon` passed before the code was reverted.
  - `cargo check -p eidos-examples --bin eidos_detect_image --features csv,neon,rayon` passed before the code was reverted.
- CM5 result:
  - `v22_grouped_exact`: 1366 detections, p95 1.800485 ms.
- Stage notes:
  - The apparent total p95 improvement was CC/publish run noise, not the pregate change.
  - Failed-local got worse versus nearby V7: `failed_local_filter_build` p95 0.241163 ms vs 0.233791 ms, `failed_local_split_build` p95 0.225523 ms vs 0.219295 ms.
- Notes:
  - Grouping equal intensities is semantically valid but slower in this hot path.
  - The code change was reverted.

## Rejected V23 code probe - full-range lean publish

- Status: rejected and reverted from the live tree.
- Baseline for comparison:
  - `V7` remains the only promoted baseline.
- First failed CM5 artifact:
  - `metrics/cm5-fastedge-runs-v23-full-range-lean-publish-matrix/20260707T144643Z_e6f8e2257853_23272239b3eb_cc55824bce40/`
- Fixed direct-join matrix artifact:
  - `metrics/cm5-fastedge-runs-v23-full-range-lean-publish-direct-join-matrix/20260707T145157Z_e6f8e2257853_99416dbcbb1b_e8fce1be8fa7/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v23-full-range-lean-publish-direct-join-verify/20260707T145230Z_e6f8e2257853_99416dbcbb1b_e8fce1be8fa7/`
- Default-on sanity artifact:
  - `metrics/cm5-fastedge-runs-v23-default-on-sanity/20260707T145502Z_e6f8e2257853_a42c58511ad4_6246bed21ae2/`
- Rejected code snapshot:
  - `/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/worktrees/eidos_v23_full_range_lean_publish`
- Tested code shape:
  - Add `FASTEDGE_DIRECT_FULL_RANGE_LEAN_PUBLISH=1`.
  - Try publishing a single full-height CC range instead of the regular top/bottom two-range publish path.
- First result:
  - `v7_current`: 1366 detections, p95 2.168870 ms.
  - `v23_full_range`: failed with 0 detections due to a panic in the two-range join boundary path.
- Failure cause:
  - The first implementation still sent the full-height range through `TraceLabeledRowrunTwoRangeJoiner`.
  - With `split_y=height`, boundary merge indexed past the row-offset array.
- Direct-join fix:
  - Bypassed two-range boundary join for the full-range path and compressed labels directly.
  - One-repeat matrix preserved 1366 detections and improved p95 from 2.276035 ms to 2.021040 ms.
  - `trace_publish` p95 dropped from 0.908363 ms to 0.768403 ms.
  - `trace_join` p95 dropped from 0.024907 ms to 0.005479 ms.
- Three-run verification:
  - `v7_current`: 1366 detections each, p95 2.206964 / 2.304285 / 1.811985 ms.
  - `v23_full_range`: 1366 detections each, p95 2.085814 / 1.955409 / 2.002366 ms.
- Why rejected:
  - The win was not stable enough to make this the new default.
  - After flipping the path default-on, the sanity run contradicted promotion:
    - `v23_default`: 1366 detections, p95 1.990892 ms.
    - `v7_optout`: 1366 detections, p95 1.777790 ms.
  - V23 reduced some publish/join spike shapes but did not reliably beat the current two-range path.
- Next lesson:
  - The two-range Rayon scheduling tail is real, but full serialization/full-range publish gives back too much work elsewhere.
  - Keep attacking avoidable CC publish work, but do it inside the existing two-range path or with a more selective/adaptive policy.

## Rejected V24 code probe - skip active-cell side output

- Status: rejected and reverted.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v24-skip-active-cell-out-matrix/20260707T150040Z_e6f8e2257853_138d3c255be4_4be332647b1f/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v24-skip-active-cell-out-verify/20260707T150105Z_e6f8e2257853_138d3c255be4_4be332647b1f/`
- Code shape:
  - Add `FASTEDGE_DIRECT_SKIP_ACTIVE_CELL_OUT=1`.
  - In `LabeledRowrunRangeEmitter::emit_lean_default_with_events`, pass `active_cells_out: None` to the row labeler and clear the side-output vector first.
- Why tested:
  - The regular two-range path writes active-cell vectors back into `Scratch`.
  - In the live detector path, those vectors are only counted for timing/work stats via `direct_active_cell_shape_counts`; they do not feed quad generation or decode.
  - This may avoid append/copy work in `ThresholdActiveCellBandEntryRunLabeler` while preserving runs, labels, quads, and detections.
- Matrix result:
  - `v7_current`: 1366 detections, p95 2.123495 ms.
  - `v24_skip_active`: 1366 detections, p95 1.987186 ms.
  - Detection set matched exactly; `direct_active_cells` dropped to zero as expected.
- Three-run verification:
  - `v7_current`: 1366 detections each, p95 1.837971 / 1.810477 / 1.806519 ms.
  - `v24_skip_active`: 1366 detections each, p95 2.031444 / 1.829625 / 1.971239 ms.
- Why rejected:
  - Passing `active_cells_out: None` forces internal scratch selection instead of the direct output selection path.
  - That preserved detections but did not save time; verified p95 regressed in two of three runs and was no better overall.
  - Active-cell retention is telemetry after publish, but the direct-output path is useful during run emission.

## Rejected V25 code probe - bulk row-offset join

- Status: rejected and reverted.
- Artifact:
  - `metrics/cm5-fastedge-runs-v25-bulk-row-offset-join-matrix/20260707T150421Z_e6f8e2257853_b15c4f76441f_411e7b910bf5/`
- Code shape:
  - Add `FASTEDGE_DIRECT_BULK_ROW_OFFSET_JOIN=1`.
  - In `append_joined_bottom_row_offsets`, pre-size the final row-offset vector and fill the bottom suffix by index instead of reserve/push/resize.
- Why tested:
  - The two-range path always joins top and bottom row offsets before boundary merge.
  - This is a semantic no-op if correct: same offsets, same runs, same labels, same boundary merge inputs.
  - It may shave a small amount of join allocator/branch overhead without changing detections.
- Matrix result:
  - `v7_current`: 1366 detections, p95 1.766225 ms.
  - `v25_bulk_offsets`: 1366 detections, p95 1.905031 ms.
- Why rejected:
  - The row-offset rewrite preserved detections but did not improve `trace_join` enough to matter.
  - Total p95 and relevant downstream stages regressed in the one-repeat matrix, so no three-run verification was justified.

## Rejected V26 env probe - clear bottom workspace after join

- Status: rejected; no code changes.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v26-clear-bottom-workspace-matrix/20260707T150735Z_e6f8e2257853_37c76c316068_d7ee0699db91/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v26-clear-bottom-workspace-verify/20260707T150757Z_e6f8e2257853_37c76c316068_d7ee0699db91/`
- Code shape:
  - No code changes.
  - Test existing `FASTEDGE_DIRECT_CLEAR_BOTTOM_WORKSPACE_AFTER_JOIN=1`.
- Why tested:
  - After two-range join, bottom-side buffers are normally retained in scratch even though the joined top-side data is the behavior path.
  - Clearing them may reduce cache pressure before ROI/decode/post without changing runs, labels, quads, or detections.
  - Risk: next-frame reallocation/reuse cost may dominate and regress timing.
- Matrix result:
  - `v7_current`: 1366 detections, p95 1.987555 ms.
  - `v26_clear_bottom`: 1366 detections, p95 1.827409 ms.
  - Detection set matched exactly.
- Three-run verification:
  - `v7_current`: 1366 detections each, p95 1.917245 / 1.825376 / 1.845381 ms.
  - `v26_clear_bottom`: 1366 detections each, p95 2.344189 / 2.154812 / 1.869130 ms.
- Why rejected:
  - The one-repeat matrix looked useful, but the three-run verification regressed in two of three runs.
  - Clearing bottom buffers likely trades cache relief for next-frame reuse/allocation churn.

## Rejected V27 env probe - current-baseline combo matrix

- Status: rejected; no code changes.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v27-current-combo-matrix/20260707T151001Z_e6f8e2257853_37c76c316068_d7ee0699db91/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v27-no-snap-no-reuse-verify/20260707T151028Z_e6f8e2257853_37c76c316068_d7ee0699db91/`
- Code shape:
  - No code changes.
  - Retest previously noisy-but-plausible env combinations against the current V7 binary:
    - source quad snap off,
    - identical-row reuse off,
    - slab bitset hybrid 128,
    - direct label range off,
    - selected combinations of those.
- Why tested:
  - Earlier V12/V13 runs showed one-repeat wins but unstable verification.
  - Current V7 CM5 p95 is now often around 1.8 ms, so a fresh matrix can show whether any combination is still worth verification.
- Matrix result:
  - `v7_current`: 1366 detections, p95 1.809779 ms.
  - `v27_no_snap`: 1366 detections, p95 1.786721 ms.
  - `v27_no_reuse`: 1366 detections, p95 1.785346 ms.
  - Other combinations were slower or only moved final-postprocess while worsening total p95.
- Three-run verification:
  - `v7_current`: 1366 detections each, p95 1.885350 / 1.970155 / 2.203239 ms.
  - `v27_no_snap`: 1366 detections each, p95 2.359954 / 2.153220 / 1.869053 ms.
  - `v27_no_reuse`: 1366 detections each, p95 1.856863 / 2.061822 / 1.936640 ms.
- Why rejected:
  - Source-snap-off reduced `final_postprocess` but made total p95 worse in verification.
  - Disabling identical-row reuse was too small/noisy and did not beat the baseline reliably.

## Rejected V28 env probe - failed-local edge-refine matrix

- Status: rejected; no code changes.
- Artifact:
  - `metrics/cm5-fastedge-runs-v28-failed-local-edge-refine-matrix/20260707T151146Z_e6f8e2257853_37c76c316068_d7ee0699db91/`
- Code shape:
  - No code changes.
  - Test failed-local edge-refine controls:
    - disable edge refine,
    - reduce max source quads,
    - reduce local search radius,
    - raise local min gain.
- Why tested:
  - `failed_local_edge_refine_build` is smaller than split build but still measurable.
  - Prior split-family pruning lost detections; edge-refine limits may be cheaper if the saved detections mostly come from split/pregate rather than edge-refine.
- Matrix result:
  - `v7_current`: 1366 detections, p95 1.789938 ms.
  - `v28_edge_off`: 1365 detections, p95 1.771509 ms.
  - `v28_edge_max2`: 1366 detections, p95 1.806656 ms.
  - `v28_edge_max1`: 1365 detections, p95 1.793831 ms.
  - `v28_edge_px1`: 1365 detections, p95 1.884927 ms.
  - `v28_edge_gain5`: 1365 detections, p95 1.892388 ms.
  - `v28_edge_max2_px1`: 1365 detections, p95 2.050064 ms.
- Why rejected:
  - Most edge-refine reductions lost one real detection.
  - The only 1366-preserving variant, max source quads 2, was slower than V7 in the same artifact.

## V29 diagnostic - hot-frame row-stage CC/publish

- Status: completed diagnostic, no code changes.
- Artifact:
  - `metrics/cm5-fastedge-runs-v29-hotframe-rowstage-diagnostic/20260707T151340Z_e6f8e2257853_37c76c316068_d7ee0699db91/`
- Code shape:
  - No code changes.
  - Run current V7 with `FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1`.
- Why tested:
  - Latest hot-frame data showed `j1` at 2.757 ms, dominated by:
    - `mask_prep`: 566 us,
    - `emit_trace_cc_runs`: 1319 us,
    - `trace_publish`: 789 us,
    - `roi_quads`: 376 us.
  - The normal run leaves `trace_publish_select`, `trace_publish_row_emit`, and `trace_publish_row_label` as zero unless row-stage profiling is enabled.
  - Need the split before changing code so the next probe targets the actual hot substage.
- Promotion gate:
  - None; this is a diagnostic version.
  - Next code probe must be named V30.
- Results:
  - `v7_current`: 1366 detections, p95 2.136402 ms.
  - `v29_rowstage`: 1366 detections, p95 2.036614 ms.
  - Row-stage profiling changes timing, so this is attribution only.
- Hot-frame `j1` row-stage breakdown:
  - `mask_prep`: 465.593 us.
  - `emit_trace_cc_runs`: 1034.278 us.
  - `trace_publish`: 697.593 us.
  - `trace_publish_select`: 57.334 us.
  - `trace_publish_row_emit`: 318.908 us.
  - `trace_publish_row_label`: 78.759 us.
  - `trace_publish_unaccounted`: 214.667 us.
  - `roi_quads`: 239.741 us.
- Lesson:
  - The hot publish work is mainly row emission plus publish overhead, not row labeling.
  - V30 should target row-run emission or publish overhead directly, not decode or final postprocess.

## V30 promoted - slab row reserve divisor

- Status: promoted current baseline.
- Worktree snapshot:
  - `/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/worktrees/eidos_v30_slab_row_cap_div8`
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v30-slab-row-cap-div-matrix/20260707T151628Z_e6f8e2257853_094a376d2e37_0468a36b5a26/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v30-slab-row-cap-div8-verify/20260707T151700Z_e6f8e2257853_094a376d2e37_0468a36b5a26/`
- Default-on sanity artifact:
  - `metrics/cm5-fastedge-runs-v30-default-on-sanity/20260707T151839Z_e6f8e2257853_89163e41ff53_337ead447144/`
- Code shape:
  - Add `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV`.
  - Change default behavior to divisor 8.
  - Explicit old path: `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=2`.
  - Reduces per-row `Vec` reserve pressure in `emit_threshold_active_cell_slab_run_entries`.
- Why tested:
  - V29 shows hot-frame publish dominated by row emission and publish overhead.
  - The slab emitter reserves `active_cells.len() / 2` capacity for every row in the slab, which can over-allocate on first hot frames.
  - This should preserve emitted runs and detections; only allocation policy changes.
- Matrix result:
  - `v7_current`: 1366 detections, p95 2.127947 ms.
  - `v30_div4`: 1366 detections, p95 2.170689 ms.
  - `v30_div8`: 1366 detections, p95 1.755510 ms.
  - `v30_div16`: 1366 detections, p95 1.809770 ms.
  - Detection set matched exactly for all cases.
- Three-run verification:
  - `v7_current`: 1366 detections each, p95 1.891368 / 1.922707 / 2.293611 ms.
  - `v30_div8`: 1366 detections each, p95 1.786329 / 1.778194 / 1.981238 ms.
- Default-on sanity:
  - `v30_default`: 1366 detections, p95 1.876738 ms.
  - `v7_div2`: 1366 detections, p95 2.145962 ms.
- Why promoted:
  - Divisor 8 preserved detections and reduced the CC/publish tail across the three-run verification.
  - It does not reach the final sub-1.5 ms goal, but it is a real improvement over V7 and is now the baseline for V31+.
  - Superseded by V34.

## Rejected V31 - slab row reserve divisor fine tune

- Status: rejected; no code changes.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v31-slab-row-cap-finetune/20260707T152149Z_e6f8e2257853_89163e41ff53_337ead447144/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v31-slab-row-cap-div12-verify/20260707T152221Z_e6f8e2257853_89163e41ff53_337ead447144/`
- Code shape:
  - No code change.
  - Test V30 code with nearby `FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV` values.
- Why tested:
  - V30 proved the old divisor 2 over-reserved row buffers and hurt the CC/publish tail.
  - Divisor 8 was best among 4/8/16, so the next data-backed step was a narrow sweep around 8 before changing the allocator policy again.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v30_default:' --case 'v31_div6:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=6' --case 'v31_div10:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=10' --case 'v31_div12:FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV=12' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v31-slab-row-cap-finetune --allow-fail`
- Matrix result:
  - `v30_default`: 1366 detections, `detect_wall` p95 1.977065 ms.
  - `v31_div6`: 1366 detections, `detect_wall` p95 2.018162 ms.
  - `v31_div10`: 1366 detections, `detect_wall` p95 1.905951 ms.
  - `v31_div12`: 1366 detections, `detect_wall` p95 1.809577 ms.
- Three-run verification:
  - `v30_default`: 1366 detections each, `detect_wall` p95 1.832649 / 1.781392 / 2.058534 ms.
  - `v31_div12`: 1366 detections each, `detect_wall` p95 1.937318 / 1.850885 / 2.023007 ms.
- Why rejected:
  - Divisor 12 looked best in the one-repeat matrix, but failed to reliably beat V30 default across the three-repeat CM5 verification.
  - V30 default divisor 8 remains the promoted baseline.

## Rejected V32 - single-pass no-filter slab append

- Status: rejected; code reverted.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v32-single-pass-append/20260707T152506Z_e6f8e2257853_df86daacec2e_7d97ccdab07d/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v32-single-pass-append-verify/20260707T152527Z_e6f8e2257853_df86daacec2e_7d97ccdab07d/`
- Code shape:
  - Temporarily added `FASTEDGE_DIRECT_SLAB_SINGLE_PASS_APPEND`.
  - When no run-support filter is active, flush each slab row and append it directly to the output run buffer in one pass.
  - Kept the existing two-pass count/reserve/append path as the default while testing.
- Why tested:
  - V30/V31 show the hot tail remains in `emit_trace_cc_runs` plus `trace_publish`.
  - The no-filter slab emitter currently flushes all slab rows, counts all emitted runs, reserves output capacity, then loops rows again to append.
  - V32 tests whether removing that count/append split is faster on CM5 without changing emitted row order, row offsets, labels, quads, or detections.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v30_default:' --case 'v32_single_pass_append:FASTEDGE_DIRECT_SLAB_SINGLE_PASS_APPEND=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v32-single-pass-append --allow-fail`
- Matrix result:
  - `v30_default`: 1366 detections, `detect_wall` p95 2.023759 ms.
  - `v32_single_pass_append`: 1366 detections, `detect_wall` p95 1.799082 ms.
  - The win came from `emit_trace_cc_runs` p95 0.996158 -> 0.955250 ms and `trace_publish` p95 0.683598 -> 0.607477 ms in that single run.
- Three-run verification:
  - `v30_default`: 1366 detections each, `detect_wall` p95 1.964959 / 1.911793 / 1.965844 ms.
  - `v32_single_pass_append`: 1366 detections each, `detect_wall` p95 1.919504 / 1.893913 / 2.117219 ms.
- Why rejected:
  - The one-repeat A/B looked useful and two verify repeats were slightly faster, but the third verification repeat regressed hard in the same CC/publish stages.
  - This says the reserve pass is not pure waste; removing it can create allocation/jitter tail under the current output-run capacity behavior.
  - V30 remains the promoted baseline.

## V33 diagnostic - V30 row-stage CC/publish profile

- Status: completed diagnostic, no code changes.
- Artifact:
  - `metrics/cm5-fastedge-runs-v33-rowstage-diagnostic/20260707T152843Z_e6f8e2257853_89163e41ff53_337ead447144/`
- Code shape:
  - Run V30 baseline with `FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1`.
  - Optional detail case may add `FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1` for counter attribution.
- Why tested:
  - V29 row-stage data was captured before V30's slab row reserve divisor change.
  - V30/V31/V32 still show the p95 tail in `emit_trace_cc_runs` plus `trace_publish`, so the next speed probe needs fresh V30-era row-stage attribution.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v30_default:' --case 'v33_rowstage:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --case 'v33_rowstage_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v33-rowstage-diagnostic --allow-fail`
- Results:
  - `v30_default`: 1366 detections, `detect_wall` p95 1.949476 ms.
  - `v33_rowstage`: 1366 detections, `detect_wall` p95 1.792290 ms.
  - `v33_rowstage_detail`: 1366 detections, `detect_wall` p95 1.873664 ms.
  - Row-stage profiling perturbs timing, so these totals are attribution only, not speed claims.
- Stage attribution:
  - `v33_rowstage_detail` p95: `emit_trace_cc_runs` 1.010075 ms, `trace_publish` 0.714610 ms.
  - `trace_publish` split p95: row emit 0.395214 ms, row label 0.093842 ms, unaccounted 0.288027 ms.
  - Hot frames are still dominated by `j1`, `j2`, `cap002`, `j5`, `cap001`, and `j3`.
- Lesson:
  - The next code probe should still target slab row emission/drain/publish mechanics.
  - V32's idea of reducing append overhead was directionally useful but unstable because it removed the count/reserve pass; V34 should keep V30's reserve pass and only change the final no-filter drain.

## V34 promoted - slab bulk drain after reserve

- Status: promoted current baseline.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v34-slab-bulk-drain/20260707T153318Z_e6f8e2257853_a59e76facb22_7d37e527661d/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v34-slab-bulk-drain-verify/20260707T153344Z_e6f8e2257853_a59e76facb22_7d37e527661d/`
- Default-on sanity artifact:
  - `metrics/cm5-fastedge-runs-v34-default-on-sanity/20260707T153552Z_e6f8e2257853_9b59f063ad63_b063f0cc752b/`
- Code shape:
  - Add `FASTEDGE_DIRECT_SLAB_BULK_DRAIN_ROWS`.
  - Change default behavior to enabled.
  - Keep V30's slab flush/count pass and the single `runs.reserve(pre_filter_run_count)` call.
  - In the no-support-filter slab path, extend from each row slice into the pre-reserved output buffer and clear the source row, instead of calling `Vec::append` for every row.
- Why tested:
  - V32 showed that reducing row append overhead can help, but removing the reserve/count split made the tail unstable.
  - `ComponentRunSpanEntry` is `Copy`, so bulk slice extension should preserve exact run values, row order, row offsets, labels, quads, and detections.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v30_default:' --case 'v34_bulk_drain:FASTEDGE_DIRECT_SLAB_BULK_DRAIN_ROWS=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v34-slab-bulk-drain --allow-fail`
- Matrix result:
  - `v30_default`: 1366 detections, `detect_wall` p95 1.854720 ms.
  - `v34_bulk_drain`: 1366 detections, `detect_wall` p95 1.790503 ms.
  - Stage movement: `emit_trace_cc_runs` p95 0.998375 -> 0.943334 ms, `trace_publish` p95 0.662128 -> 0.613211 ms.
- Three-run verification:
  - `v30_default`: 1366 detections each, `detect_wall` p95 1.843834 / 1.851162 / 2.095390 ms.
  - `v34_bulk_drain`: 1366 detections each, `detect_wall` p95 1.807861 / 1.805926 / 1.803672 ms.
- Default-on sanity:
  - `v34_default`: 1366 detections, `detect_wall` p95 1.777677 ms.
  - `v30_bulk_off`: 1366 detections, `detect_wall` p95 1.971443 ms.
- Why promoted:
  - V34 preserved detections and beat V30 in all three CM5 verification repeats.
  - It is still above the final sub-1.5 ms goal, but it is the fastest verified current baseline.

## Rejected V35 - coalesce consecutive full-cell slab spans

- Status: rejected; code reverted.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v35-full-coalesce/20260707T153915Z_e6f8e2257853_a502b7107f01_6f23aac0d162/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v35-full-coalesce-verify/20260707T153940Z_e6f8e2257853_a502b7107f01_6f23aac0d162/`
- Default-on sanity artifact:
  - `metrics/cm5-fastedge-runs-v35-default-on-sanity/20260707T154144Z_e6f8e2257853_0dadcf6ebc6e_cfd644aba176/`
- Code shape:
  - Temporarily added `FASTEDGE_DIRECT_SLAB_FULL_COALESCE`.
  - In `emit_threshold_active_cell_slab_run_entries`, merge consecutive `full_cell` spans that are adjacent/overlapping under the same `merge_gap` rule before pushing to each slab row.
  - Keep this limited to consecutive full cells only; partial cells still take the existing grouped/bitmask paths.
- Why tested:
  - The current full-cell branch pushes one span per row per full cell, even when `push_pending_component_run_entry` immediately merges adjacent spans.
  - Coalescing should preserve final row runs because it only pre-applies the same merge that pending-run logic already performs.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v34_default:' --case 'v35_full_coalesce:FASTEDGE_DIRECT_SLAB_FULL_COALESCE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v35-full-coalesce --allow-fail`
- Matrix result:
  - `v34_default`: 1366 detections, `detect_wall` p95 2.057456 ms.
  - `v35_full_coalesce`: 1366 detections, `detect_wall` p95 1.895867 ms.
  - Stage movement: `emit_trace_cc_runs` p95 1.184852 -> 1.056306 ms, `trace_publish` p95 0.795023 -> 0.674690 ms.
- Three-run verification:
  - `v34_default`: 1366 detections each, `detect_wall` p95 2.161953 / 1.910080 / 1.949526 ms.
  - `v35_full_coalesce`: 1366 detections each, `detect_wall` p95 1.890870 / 1.844982 / 1.978401 ms.
- Default-on sanity:
  - `v35_default`: 1366 detections, `detect_wall` p95 2.268018 ms.
  - `v34_full_coalesce_off`: 1366 detections, `detect_wall` p95 1.917389 ms.
- Why rejected:
  - The matrix and verification looked promising, but default-on sanity contradicted promotion: V35 default was much slower than explicit V34 behavior in the same artifact.
  - Since this is not stable enough to become the baseline, the code was reverted and V34 remains current.

## Rejected V36 - carry no-filter slab row ranges

- Status: rejected; code reverted.
- Artifact:
  - `metrics/cm5-fastedge-runs-v36-label-ranges/20260707T154616Z_e6f8e2257853_d4d5833d76a2_2fc80ac73fda/`
- Code shape:
  - Temporarily added `FASTEDGE_DIRECT_SLAB_LABEL_RANGES`.
  - In the default no-support-filter slab emit path, copy the just-written row start/end offsets into scratch and use those ranges directly in the label loop.
  - Keep `row_offsets` unchanged and keep support-filter/bitset paths unchanged.
- Why tested:
  - V33 shows row-label work is smaller than row emit, but the default slab branch still rereads and clamps `row_offsets` for every row immediately after writing them.
  - This should preserve outputs because the carried ranges are derived from the same `row_offsets` values used by the existing code.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v34_default:' --case 'v36_label_ranges:FASTEDGE_DIRECT_SLAB_LABEL_RANGES=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v36-label-ranges --allow-fail`
- Matrix result:
  - `v34_default`: 1366 detections, `detect_wall` p95 1.923949 ms.
  - `v36_label_ranges`: 1366 detections, `detect_wall` p95 2.020742 ms.
  - Stage movement was not acceptable: `emit_trace_cc_runs` p95 1.067390 -> 1.056133 ms, but `trace_publish` p95 0.688392 -> 0.703456 ms and total p95 regressed.
- Why rejected:
  - The carried ranges preserved detections but did not reduce the tail; the extra scratch work was not worth it.
  - V34 remains the current baseline.

## V37 diagnostic - V34 row-stage CC/publish profile

- Status: completed diagnostic, no detector behavior changes.
- Artifact:
  - `metrics/cm5-fastedge-runs-v37-v34-rowstage-diagnostic/20260707T154838Z_e6f8e2257853_9b59f063ad63_b063f0cc752b/`
- Code shape:
  - Run V34 baseline with `FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1`.
  - Detail case adds `FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1`.
- Why tested:
  - V33 row-stage attribution was captured before V34's slab bulk-drain default.
  - V35 and V36 rejected two small local optimizations, so the next V38 probe should be chosen from fresh V34 row-stage data.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v34_default:' --case 'v37_rowstage:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --case 'v37_rowstage_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v37-v34-rowstage-diagnostic --allow-fail`
- Overview result:
  - `v34_default`: 1366 detections, `detect_wall` p95 1.993885 ms.
  - `v37_rowstage`: 1366 detections, `detect_wall` p95 1.914447 ms.
  - `v37_rowstage_detail`: 1366 detections, `detect_wall` p95 2.055056 ms.
- Stage attribution:
  - `v34_default` p95: `emit_trace_cc_runs` 1.058578 ms, `trace_publish` 0.742521 ms, `trace_relabel` 0.182814 ms, `decode_post` 0.385796 ms.
  - `v37_rowstage` p95: `emit_trace_cc_runs` 0.962893 ms, `trace_publish` 0.594926 ms, `trace_publish_select` 0.050207 ms, `trace_publish_row_emit` 0.335883 ms, `trace_publish_row_label` 0.095294 ms, `trace_publish_unaccounted` 0.079777 ms, `trace_relabel` 0.186475 ms, `decode_post` 0.425265 ms.
  - `v37_rowstage_detail` p95: `emit_trace_cc_runs` 1.156856 ms, `trace_publish` 0.801693 ms, `trace_publish_select` 0.054565 ms, `trace_publish_row_emit` 0.398637 ms, `trace_publish_row_label` 0.094804 ms, `trace_publish_unaccounted` 0.344144 ms, `trace_relabel` 0.180091 ms, `decode_post` 0.381869 ms.
- Hot-frame notes:
  - `m6` in detail mode is the worst frame: wall 2.706 ms, emit 2.071 ms, publish 1.865 ms, row emit 0.110 ms, row label 0.041 ms, publish unaccounted 1.674 ms.
  - `j1`, `j2`, `g5-cap006`, `g5-cap001`, `cap001`, and `j3` remain the p95/tail frames.
- Lesson:
  - V34's remaining tail is still in CC run emission and publish/relabel plumbing, not decode.
- The next version must be `V38`; it should either split the publish unaccounted bucket more cleanly or remove work from the CC/publish path. No unnamed code probes.

## V38 diagnostic - split two-range publish child buckets

- Status: completed diagnostic, instrumentation only.
- Artifact:
  - `metrics/cm5-fastedge-runs-v38-publish-split/20260707T155632Z_e6f8e2257853_88593b67a3e0_ffcec925cd49/`
- Code shape:
  - Extend the two-range publish report to carry per-side `select`, `row_emit`, and `row_label` times.
  - Surface those fields through `LiveFastedgeTiming` and `detect_image` summary/timing stats.
  - Keep detector behavior unchanged; this version is for attribution only.
- Why testing:
  - V37 showed two different tail modes mixed together:
    - Some frames have `trace_publish` close to one side's `top/bottom_publish_us`, so the real work is inside one range.
    - Some frames have `trace_publish` much larger than both sides, so the gap is likely Rayon scheduling/wait or unmeasured publisher wrapper work.
  - V38 should identify whether the next speed version should target slab row emit, range setup/report overhead, or the parallel split itself.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v34_default:' --case 'v38_publish_split:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --case 'v38_publish_split_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v38-publish-split --allow-fail`
- Overview result:
  - `v34_default`: 1366 detections, `detect_wall` p95 2.021370 ms.
  - `v38_publish_split`: 1366 detections, `detect_wall` p95 2.066130 ms.
  - `v38_publish_split_detail`: 1366 detections, `detect_wall` p95 2.078542 ms.
  - V38 instrumentation perturbs total timing, so totals are attribution only.
- Stage attribution:
  - `v38_publish_split` p95: `trace_publish` 0.728613 ms, `top` 0.505841 ms, `bottom` 0.376429 ms, `top_row_emit` 0.339786 ms, `bottom_row_emit` 0.239167 ms, `top_unaccounted` 0.037909 ms, `bottom_unaccounted` 0.025452 ms, outer `trace_publish_unaccounted` 0.329226 ms.
  - `v38_publish_split_detail` p95: `trace_publish` 0.794040 ms, `top` 0.579512 ms, `bottom` 0.398544 ms, `top_row_emit` 0.411603 ms, `bottom_row_emit` 0.276922 ms, `top_unaccounted` 0.032735 ms, `bottom_unaccounted` 0.024287 ms, outer `trace_publish_unaccounted` 0.342772 ms.
- Hot-frame notes:
  - Per-range internal unaccounted is small; the unexplained time is mostly outside the range child buckets.
  - `cap016` in detail mode hit a bad outer publish gap: publish 2.345 ms, top 0.390 ms, bottom 0.263 ms, outer gap 1.955 ms.
  - `cap001` shows real split imbalance: top 0.576 ms, bottom 1.093 ms, bottom row emit 0.948 ms.
  - Several p95 frames have top heavier than bottom by about 0.15-0.30 ms.
- Lesson:
  - The per-side row emit/label accounting is good enough now; there is not a large hidden per-range setup bucket.
  - The next speed probe should be named V39 and test the existing adaptive split path before larger code changes.

## Rejected V39 - adaptive two-range split

- Status: rejected for default; no code changes kept.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v39-auto-split/20260707T155737Z_e6f8e2257853_88593b67a3e0_ffcec925cd49/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v39-auto-split-verify/20260707T155810Z_e6f8e2257853_88593b67a3e0_ffcec925cd49/`
- Code shape:
  - Run V38/V34 code with existing `FASTEDGE_DIRECT_AUTO_SPLIT=1`.
  - Keep the same detector behavior otherwise.
- Why testing:
  - V38 shows top/bottom imbalance on several hot frames.
  - The code already has an adaptive split chooser, so this is a cheap low-risk probe before rewriting the publisher.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v34_default:' --case 'v39_auto_split:FASTEDGE_DIRECT_AUTO_SPLIT=1' --case 'v39_auto_split_profile:FASTEDGE_DIRECT_AUTO_SPLIT=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v39-auto-split --allow-fail`
- Matrix result:
  - `v34_default`: 1366 detections, `detect_wall` p95 2.225137 ms.
  - `v39_auto_split`: 1366 detections, `detect_wall` p95 2.336337 ms.
  - `v39_auto_split_profile`: 1366 detections, `detect_wall` p95 2.039304 ms.
  - The profiled case showed better top/bottom balance, but cannot be used as an unprofiled speed claim.
- Three-run verification:
  - `v34_default`: 1366 detections each, `detect_wall` p95 2.310408 / 1.950818 / 2.554526 ms.
  - `v39_auto_split`: 1366 detections each, `detect_wall` p95 2.453653 / 2.003724 / 2.081259 ms.
- Why rejected:
  - Adaptive split helped two of three verification repeats but lost one repeat and did not get near the sub-1.5 ms target.
  - It does balance per-side publish work in the profiled case, but the unprofiled path is not stable enough to promote as a baseline.

## Rejected V40 - existing serial four-band split

- Status: rejected; no code changes kept.
- Artifact:
  - `metrics/cm5-fastedge-runs-v40-four-band-serial/20260707T155914Z_e6f8e2257853_88593b67a3e0_ffcec925cd49/`
- Code shape:
  - Run the existing `FASTEDGE_DIRECT_SPLIT_BANDS=4` path as-is.
  - This path is expected to be serial inside the current four-band publisher; the goal is to see whether the band split shape is worth parallelizing.
- Why testing:
  - V38/V39 show top/bottom imbalance, but adaptive two-way split is not stable enough.
  - Before implementing a four-band parallel publisher, verify that four-band data shape preserves detections and gives useful stage attribution.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v34_default:' --case 'v40_four_band_serial:FASTEDGE_DIRECT_SPLIT_BANDS=4' --case 'v40_four_band_serial_profile:FASTEDGE_DIRECT_SPLIT_BANDS=4,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v40-four-band-serial --allow-fail`
- Result:
  - `v34_default`: 1366 detections, `detect_wall` p95 2.079619 ms.
  - `v40_four_band_serial`: 1366 detections, `detect_wall` p95 2.462945 ms.
  - `v40_four_band_serial_profile`: 1366 detections, `detect_wall` p95 2.530861 ms.
  - Four-band moved the work into `emit_trace_cc_runs`: p95 1.593319 / 1.665117 ms for the V40 cases.
- Why rejected:
  - The existing four-band serial path is much slower than V34.
  - It does not justify promotion; if revisited, it would need a separate parallel implementation, not this env default.

## Rejected V41 - disable two-range parallel path

- Status: rejected; no code changes kept.
- Artifact:
  - `metrics/cm5-fastedge-runs-v41-serial-nomask/20260707T160011Z_e6f8e2257853_88593b67a3e0_ffcec925cd49/`
- Code shape:
  - Run with `FASTEDGE_DIRECT_RUNS_NOMASK_PAR=0`.
  - Keep all other V34 defaults unchanged.
- Why testing:
  - V38 showed large outer publish gaps that look like Rayon scheduling/wait overhead on some frames.
  - V41 checks whether avoiding the two-range parallel publisher improves tail stability enough to offset losing parallelism.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v34_default:' --case 'v41_serial_nomask:FASTEDGE_DIRECT_RUNS_NOMASK_PAR=0' --case 'v41_serial_nomask_profile:FASTEDGE_DIRECT_RUNS_NOMASK_PAR=0,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v41-serial-nomask --allow-fail`
- Result:
  - `v34_default`: 1366 detections, `detect_wall` p95 1.769333 ms.
  - `v41_serial_nomask`: 589 detections, `detect_wall` p95 3.498193 ms.
  - `v41_serial_nomask_profile`: 589 detections, `detect_wall` p95 3.356144 ms.
- Why rejected:
  - This env gate does not preserve the V34 detection path; it changes ROI behavior and drops most detections.
  - It cannot be used as a serial-vs-parallel speed comparison.

## V42 promoted - slab bitset row emitter

- Status: promoted current baseline.
- Worktree snapshot:
  - `/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/worktrees/eidos_v42_slab_bitset`
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v42-slab-bitset/20260707T160146Z_e6f8e2257853_88593b67a3e0_ffcec925cd49/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v42-slab-bitset-verify/20260707T160221Z_e6f8e2257853_88593b67a3e0_ffcec925cd49/`
- Default-on sanity artifact:
  - `metrics/cm5-fastedge-runs-v42-default-on-sanity/20260707T160405Z_e6f8e2257853_9cfe0396b802_9621455e8786/`
- Code shape:
  - Change `tools/fastedge-env` default `FASTEDGE_DIRECT_SLAB_BITSET_ROWS` from `0` to `1`.
  - Keep existing bitset defaults from `tools/fastedge-env`: fast scan on, scan-all-rows on, hybrid max active cells 64.
  - Keep all other V34 defaults unchanged.
- Why testing:
  - V38 showed per-range setup is small and row emit is the main accounted publish child.
  - The bitset slab emitter is already implemented and may reduce per-cell row append/pending overhead for selected bands.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v34_default:' --case 'v42_slab_bitset:FASTEDGE_DIRECT_SLAB_BITSET_ROWS=1' --case 'v42_slab_bitset_profile:FASTEDGE_DIRECT_SLAB_BITSET_ROWS=1,FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v42-slab-bitset --allow-fail`
- Matrix result:
  - `v34_default`: 1366 detections, `detect_wall` p95 2.310767 ms.
  - `v42_slab_bitset`: 1366 detections, `detect_wall` p95 1.843128 ms.
  - `v42_slab_bitset_profile`: 1366 detections, `detect_wall` p95 2.143419 ms.
  - Stage movement in the unprofiled matrix: `emit_trace_cc_runs` p95 1.383729 -> 1.012217 ms, `trace_publish` p95 0.840151 -> 0.611761 ms.
- Three-run verification:
  - `v34_default`: 1366 detections each, `detect_wall` p95 2.014950 / 1.793023 / 1.931127 ms.
  - `v42_slab_bitset`: 1366 detections each, `detect_wall` p95 1.843144 / 1.895185 / 1.823024 ms.
  - Average p95 across the three repeats: V34 1.913033 ms, V42 1.853784 ms.
- Default-on sanity:
  - `v42_default`: 1366 detections, `detect_wall` p95 1.911942 ms.
  - `v34_bitset_off`: 1366 detections, `detect_wall` p95 2.063694 ms.
  - Default-on stage movement: `emit_trace_cc_runs` p95 0.993272 ms vs 1.269829 ms with bitset off; `trace_publish` p95 0.646886 ms vs 0.792276 ms with bitset off.
- Why promoted:
  - V42 preserved all 1366 detections in matrix, three-run verification, and default-on sanity.
  - It reduced the CC/publish tail and gave a lower average and worst p95 than V34 across verification.
  - It is still above the final sub-1.5 ms goal, so V42 is a better baseline, not the endpoint.

## Rejected V43 - slab bitset tuning matrix

- Status: rejected; no code changes kept.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v43-slab-bitset-tuning/20260707T160617Z_e6f8e2257853_9cfe0396b802_9621455e8786/`
- Extended matrix artifact:
  - `metrics/cm5-fastedge-runs-v43-slab-bitset-hybrid-extended/20260707T160651Z_e6f8e2257853_9cfe0396b802_9621455e8786/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v43-slab-bitset-tuning-verify/20260707T160716Z_e6f8e2257853_9cfe0396b802_9621455e8786/`
- Code shape:
  - Start from promoted V42.
  - Test existing bitset gates around dirty clearing, nonzero-row scans, scan-all-row behavior, and hybrid active-cell threshold.
- Why testing:
  - V42 proves the slab bitset path is beneficial, but it still leaves `emit_trace_cc_runs` near 1.0 ms p95.
  - The next cheapest move is tuning the bitset emitter's existing controls before writing new code.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v42_default:' --case 'v43_dirty:FASTEDGE_DIRECT_SLAB_BITSET_DIRTY_SCAN=1' --case 'v43_nonzero:FASTEDGE_DIRECT_SLAB_BITSET_NONZERO_ROWS=1' --case 'v43_sparse_scan:FASTEDGE_DIRECT_SLAB_BITSET_SCAN_ALL_ROWS=0,FASTEDGE_DIRECT_SLAB_BITSET_NONZERO_ROWS=1' --case 'v43_hybrid128:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=128' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v43-slab-bitset-tuning --allow-fail`
- Matrix result:
  - First matrix preserved 1366 detections in all cases.
  - `v43_dirty`: p95 1.916792 ms.
  - `v43_hybrid128`: p95 1.903209 ms.
  - Extended matrix again preserved 1366 and showed `v43_hybrid256` p95 1.813690 ms, but this did not survive verification.
- Three-run verification:
  - `v42_default`: 1366 detections each, `detect_wall` p95 average 1.909379 ms.
  - `v43_hybrid256`: 1366 detections each, `detect_wall` p95 average 2.254282 ms.
  - `v43_dirty_hybrid128`: 1366 detections each, `detect_wall` p95 average 2.239866 ms.
- Why rejected:
  - The single-run tuning wins were not stable over three repeats.
  - V42 remains the current baseline.

## Rejected V44 - cache slab bitset env gates

- Status: rejected; code reverted.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v44-cached-bitset-env/20260707T160928Z_e6f8e2257853_e62e74e7849a_ff0692d6b247/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v44-cached-bitset-env-verify/20260707T160950Z_e6f8e2257853_e62e74e7849a_ff0692d6b247/`
- Code shape:
  - Temporarily cached slab bitset env gate helpers in `row_threshold_runs.rs` with `OnceLock`, matching nearby hot gates.
  - Did not change V42 defaults or detection logic.
- Why testing:
  - V42 calls the bitset gate helpers inside the hot slab-band loop.
  - Avoiding repeated env parsing should be a small but low-risk overhead removal.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v42_default:' --case 'v44_cached_bitset_env:' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v44-cached-bitset-env --allow-fail`
- Matrix result:
  - `v42_default`: 1366 detections, `detect_wall` p95 1.851238 ms.
  - `v44_cached_bitset_env`: 1366 detections, `detect_wall` p95 1.826628 ms.
  - Stage movement looked promising once: `emit_trace_cc_runs` p95 0.987951 -> 0.948059 ms, `trace_publish` p95 0.631688 -> 0.585997 ms.
- Three-run verification:
  - `v42_default`: 1366 detections each, average `detect_wall` p95 1.922119 ms.
  - `v44_cached_bitset_env`: 1366 detections each, average `detect_wall` p95 1.987652 ms.
- Why rejected:
  - The single-run improvement did not survive verification.
  - Code was reverted and V42 remains the current baseline.

## V45 promoted - failed-local split after transform

- Status: promoted current baseline.
- Worktree snapshot:
  - `/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/worktrees/eidos_v45_failed_local_split_after`
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v45-failed-local-prune/20260707T161709Z_e6f8e2257853_9cfe0396b802_9621455e8786/`
- Order matrix artifact:
  - `metrics/cm5-fastedge-runs-v45-failed-local-order/20260707T161759Z_e6f8e2257853_9cfe0396b802_9621455e8786/`
- Env verification artifact:
  - `metrics/cm5-fastedge-runs-v45-failed-local-verify/20260707T161827Z_e6f8e2257853_9cfe0396b802_9621455e8786/`
- Combo artifact:
  - `metrics/cm5-fastedge-runs-v45-failed-local-combo/20260707T161855Z_e6f8e2257853_9cfe0396b802_9621455e8786/`
- Default-on sanity artifact:
  - `metrics/cm5-fastedge-runs-v45-default-on-sanity/20260707T161958Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Default-on verification artifact:
  - `metrics/cm5-fastedge-runs-v45-default-on-verify/20260707T162011Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Code shape:
  - Start from promoted `V42`.
  - Change `tools/fastedge-env` default `FASTEDGE_LIVE_FAILED_QUAD_SPLIT_AFTER_TRANSFORMS` to `1`.
  - Keep failed-local search and split enabled; do not reduce split output/attempt caps.
  - Target stage: `decode_post`, especially `failed_local_filter_build` and `failed_local_split_build`.
- Why testing:
  - V42 default-on sanity shows `decode_post` p95 0.376524 ms while the actual `failed_local_decode` p95 is only 0.019066 ms.
  - The expensive child is fallback candidate construction: `failed_local_filter_build` p95 0.235447 ms and `failed_local_split_build` p95 0.219872 ms.
  - `decode_pass_stats.csv` shows failed-local adds real detections, so V45 should measure narrower fallback generation before deleting it.
- First CM5 matrix command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v42_default:' --case 'v45_split_out4:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_OUTPUT_PER_SOURCE=4' --case 'v45_split_out3:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_OUTPUT_PER_SOURCE=3' --case 'v45_split_attempt24:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE=24' --case 'v45_split_out4_attempt24:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_OUTPUT_PER_SOURCE=4,FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE=24' --case 'v45_no_transforms:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_TRANSFORMS_ENABLED=0' --case 'v45_no_split:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_VARIANTS=0' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v45-failed-local-prune --allow-fail`
- Secondary CM5 matrix command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v42_default:' --case 'v45_edge_pre:FASTEDGE_LIVE_FAILED_QUAD_EDGE_REFINE_AFTER_TRANSFORMS=0' --case 'v45_split_after:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_AFTER_TRANSFORMS=1' --case 'v45_edge_pre_split_after:FASTEDGE_LIVE_FAILED_QUAD_EDGE_REFINE_AFTER_TRANSFORMS=0,FASTEDGE_LIVE_FAILED_QUAD_SPLIT_AFTER_TRANSFORMS=1' --case 'v45_edge_max2:FASTEDGE_LIVE_FAILED_QUAD_EDGE_REFINE_MAX_SOURCE_QUADS=2' --case 'v45_point_hamming0:FASTEDGE_LIVE_FAILED_QUAD_LOCAL_PREGATE_POINT_MAX_HAMMING=0' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v45-failed-local-order --allow-fail`
- Default-on verification command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v42_split_before:FASTEDGE_LIVE_FAILED_QUAD_SPLIT_AFTER_TRANSFORMS=0' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v45-default-on-verify --allow-fail`
- Result:
  - First matrix:
    - `v45_split_out4` preserved 1366 but did not beat V42 (`detect_wall` p95 1.850141 ms vs V42 1.844575 ms).
    - More aggressive caps lost detections: `v45_split_out3` 1365, `v45_split_attempt24` 1362, `v45_split_out4_attempt24` 1362.
    - Removing transforms lost detections: `v45_no_transforms` 1364.
    - Removing split was faster but invalid: `v45_no_split` 1339 detections, p95 1.727919 ms.
  - Order matrix:
    - `v45_split_after` preserved 1366 and beat same-run V42 total p95: 1.827178 ms vs 2.046806 ms.
    - `v45_point_hamming0` also preserved 1366 but was not clearly better than split-after.
    - The combined `v45_split_after_point_hamming0` preserved 1366 but did not beat split-after alone in the combo matrix.
  - Env three-run verification:
    - `v42_default`: 1366 detections each, p95 2.140801 / 1.905527 / 2.128934 ms, average 2.058421 ms.
    - `v45_split_after`: 1366 detections each, p95 1.875787 / 1.966071 / 1.801399 ms, average 1.881086 ms.
    - `v45_point_hamming0`: 1366 detections each, p95 1.827904 / 1.976480 / 1.847585 ms, average 1.883990 ms.
  - Default-on verification after changing `tools/fastedge-env`:
    - `v45_default`: 1366 detections each, p95 1.808225 / 1.818924 / 1.930844 ms, average 1.852664 ms.
    - `v42_split_before`: 1366 detections each, p95 1.822773 / 2.278767 / 2.137410 ms, average 2.079650 ms.
- Decision:
  - Promote V45 as the current baseline.
  - The original micro-hypothesis was only partly right: V45 does not materially reduce `failed_local_split_build` p95; instead, moving split after transform/refilter preserves detections and improves total wall-time tail stability in repeated CM5 verification.
  - The goal remains open: V45 is still above the sub-1.5 ms p95 target.

## Rejected V46 - env-gated serial two-range publish

- Status: rejected; code reverted.
- Artifact:
  - `metrics/cm5-fastedge-runs-v46-serial-publish/20260707T162532Z_e6f8e2257853_d52515bc2780_5f11bf164c41/`
- Code shape:
  - Start from promoted `V45`.
  - Temporarily add explicit env gate `FASTEDGE_DIRECT_TWO_RANGE_PUBLISH_SERIAL=1` inside `TraceLabeledRowrunTwoRangePublisher::publish` to run the existing top and bottom range emitters sequentially instead of through `rayon::join`.
  - Keep the same two-range publisher/joiner data path; do not use the old broader `FASTEDGE_DIRECT_RUNS_NOMASK_PAR=0` path that lost detections in V41.
- Why testing:
  - V45 still has p95 around 1.85 ms.
  - Hot frames can show large `trace_publish_unaccounted`/outer publish gaps even with small trace ROI counts, for example `cap017` in V45 r03 had only 12 trace ROIs but about 1.9 ms `trace_publish`.
  - This checks whether Rayon scheduling/wait tail is costing more than two-way parallelism saves on this stage.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v46_serial_publish:FASTEDGE_DIRECT_TWO_RANGE_PUBLISH_SERIAL=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v46-serial-publish --allow-fail`
- Result:
  - `v45_default`: 1366 detections, `detect_wall` p95 1.936715 ms.
  - `v46_serial_publish`: 1366 detections, `detect_wall` p95 2.036426 ms.
  - Serial publish reduced `decode_post` p95 in this one run (0.406312 -> 0.360805 ms) but worsened total wall p95 and publish/hull-related timing.
- Decision:
  - Reject. Blanket serial publish preserves detections but loses speed; V45 remains current baseline.
  - Code was reverted. If revisited, it needs an adaptive scheduling hint, not a blanket serial switch.

## Rejected V47 - mask prep env gate matrix

- Status: rejected; no code changes kept.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v47-mask-prep-env/20260707T162949Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Combo artifact:
  - `metrics/cm5-fastedge-runs-v47-mask-prep-combo/20260707T163040Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Verification artifact:
  - `metrics/cm5-fastedge-runs-v47-mask-prep-verify/20260707T163056Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Focused verification artifact:
  - `metrics/cm5-fastedge-runs-v47-mask-prep-verify2/20260707T163121Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Code shape:
  - Start from promoted `V45`.
  - No code changes; test existing mask prep/cell16/grid env gates.
- Why testing:
  - V45 still has `mask_prep` p95 around 0.36-0.40 ms and `mask_cell_stats` p95 around 0.21-0.26 ms.
  - The current defaults already enable several optimized-looking paths, but this checks CM5 reality before writing a new prep implementation.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v47_no_hot4:FASTEDGE_CELL16_STATS_HOT4=0' --case 'v47_no_approx_mean:FASTEDGE_CELL16_APPROX_MEAN=0' --case 'v47_no_regular_copy:FASTEDGE_CELL_STATS_REGULAR_COPY=0' --case 'v47_no_pair_cell16:FASTEDGE_PAIR_CELL16=0' --case 'v47_no_quad_cell16:FASTEDGE_QUAD_CELL16=0' --case 'v47_no_native_prepare:FASTEDGE_DIRECT_NATIVE_PREPARE=0' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v47-mask-prep-env --allow-fail`
- Result:
  - First matrix preserved 1366 detections for all cases.
  - Plausible one-run cases:
    - `v47_no_regular_copy`: p95 1.841885 ms vs V45 1.884039 ms.
    - `v47_no_pair_cell16`: p95 1.846085 ms vs V45 1.884039 ms.
  - Combo run preserved 1366 and showed `v47_no_regular_no_pair` p95 1.838187 ms, but V45 in the same combo run had a large outlier.
  - First three-run verify:
    - `v45_default`: p95 2.129193 / 1.895246 / 1.908050 ms, average 1.977496 ms.
    - `v47_no_regular_no_pair`: p95 1.845578 / 1.865421 / 1.938861 ms, average 1.883287 ms.
    - `v47_no_regular_copy`: p95 2.266202 / 1.894567 / 1.875529 ms, average 2.012099 ms.
  - Focused second three-run verify:
    - `v45_default`: p95 2.187705 / 1.805042 / 1.812474 ms, average 1.935074 ms.
    - `v47_no_regular_no_pair`: p95 1.860698 / 1.978780 / 1.977268 ms, average 1.938915 ms.
  - Read-only code inspection found most tested cell16 envs are preset entries, not active implementation gates in the current `cell_size=16`, `tile_size=32` prepare path. `FASTEDGE_CELL_STATS_REGULAR_COPY` is a real gate, but its copy branch requires `tile_size == cell_size`, so it should not fire in the current path.
- Decision:
  - Reject. V47 does not consistently beat V45 and mostly tests preset/no-op gates.
  - Keep V45 as current baseline. Next work should use stronger attribution, not keep toggling stale env defaults.

## V48 diagnostic - V45 row-stage attribution refresh

- Status: completed diagnostic.
- Artifact:
  - `metrics/cm5-fastedge-runs-v48-v45-rowstage/20260707T163223Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Code shape:
  - Start from promoted `V45`.
  - No behavior change; use existing row-stage profiling instrumentation.
- Why testing:
  - V47 showed mask-prep preset gates are not a reliable path.
  - V45 remains dominated by upstream CC/publish and mask/prepare tails, but the last detailed publish split was before V45.
  - Refresh current top/bottom publish child buckets before picking the next code probe.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v48_rowstage:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --case 'v48_rowstage_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v48-v45-rowstage --allow-fail`
- Result:
  - `v45_default`: 1366 detections, `detect_wall` p95 1.976041 ms.
  - `v48_rowstage`: 1366 detections, `detect_wall` p95 1.852413 ms.
  - `v48_rowstage_detail`: 1366 detections, `detect_wall` p95 2.321058 ms.
  - `v48_rowstage` attribution:
    - `emit_trace_cc_runs` p95 0.981083 ms.
    - `trace_publish` p95 0.628254 ms.
    - `trace_publish_row_emit` p95 0.359086 ms.
    - `trace_publish_row_label` p95 0.097153 ms.
    - `trace_publish_select` p95 0.048778 ms.
    - `trace_publish_unaccounted` p95 0.134586 ms, but max 0.826777 ms.
    - Top side is heavier: `top_row_emit` p95 0.359086 ms vs `bottom_row_emit` p95 0.244066 ms.
  - Hot-frame examples:
    - `j2`: row emit 0.442 ms, row label 0.146 ms, top publish 0.693 ms vs bottom 0.400 ms.
    - `j1`: row emit 0.321 ms, top/bottom publish nearly balanced around 0.48-0.49 ms.
    - `cap001`: work counter is large (1,127,038), row emit 0.380 ms, row label 0.101 ms.
- Decision:
  - Diagnostic only; no default change.
  - Next speed work should target row emit/label cost inside the two-range publisher, not blanket serial scheduling.

## V49 diagnostic - skip reported mask pixel count gates

- Status: diagnostic; not promoted.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v49-skip-pixel-counts/20260707T163332Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v49-skip-pixel-counts-verify/20260707T163348Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Code shape:
  - Start from promoted `V45`.
  - No code changes; test existing skip gates around reported mask pixel totals.
- Why testing:
  - V48 shows row emit is the largest accounted publish child.
  - Current hot rowrun config appears to have `count_pixels=false`, but there are existing gates that may avoid some reported mask-pixel accounting in direct/trace paths.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v49_skip_run_pixels:FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1' --case 'v49_skip_trace_pixels:FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1' --case 'v49_skip_both_pixels:FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS=1,FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v49-skip-pixel-counts --allow-fail`
- Result:
  - Matrix preserved 1366 detections for all cases.
  - Matrix one-run totals:
    - `v45_default`: `detect_wall` p95 2.491094 ms. This run had a noisy V45 tail.
    - `v49_skip_trace_pixels`: 1366 detections, `detect_wall` p95 1.884309 ms.
    - `v49_skip_both_pixels`: 1366 detections, `detect_wall` p95 1.887887 ms.
  - Three-run verification preserved 1366 detections for all cases.
  - Verification:
    - `v45_default`: p95 2.254231 / 1.839089 / 1.946668 ms, average 2.013329 ms.
    - `v49_skip_trace_pixels`: p95 2.210397 / 1.835886 / 2.022875 ms, average 2.023053 ms.
    - `v49_skip_both_pixels`: p95 2.049932 / 1.859281 / 1.803710 ms, average 1.904308 ms.
- Decision:
  - Do not promote yet. `v49_skip_both_pixels` beat the noisy same-run V45 average, but it did not beat the already promoted V45 default-on verification average of 1.852664 ms.
  - No code changes were made. V45 remains current baseline.
  - If this idea is revisited, it must be a new versioned focused verification, not an unlabelled retry.

## Rejected V50 - trusted slab-bitset row slices

- Status: rejected; code reverted.
- Artifact:
  - `metrics/cm5-fastedge-runs-v50-trusted-slab-rows/20260707T163853Z_e6f8e2257853_193888192fde_7371dd472a39/`
- Code shape:
  - Start from promoted `V45`.
  - In `crates/mask/src/row_threshold_runs.rs`, update `emit_threshold_active_cell_slab_bitset_run_entries` to validate the gray row range once with `validate_slab_gray_rows`.
  - Replace repeated per-row `row_base.saturating_add(width) > gray.len()` checks in the grouped and single partial-cell bitset loops with the existing validated `slab_gray_row` helper.
  - Keep detector behavior, defaults, merge gap, bitset scan mode, Rayon thread count, and decode path unchanged.
- Why testing:
  - V48 shows the current largest accounted publish child is `trace_publish_row_emit` p95 0.359086 ms.
  - The slab bitset emitter is the default V45 row emit path, and its inner loops currently do defensive row bounds work repeatedly even though the non-bitset slab emitter validates once.
  - This should be a behavior-preserving hot-loop cleanup; expected win is small but real if bounds/saturating arithmetic is visible on CM5.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v50_trusted_slab_rows:' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v50-trusted-slab-rows --allow-fail`
  - If the one-run matrix preserves at least 1366 detections and improves timing, verify with `--repeats 3` under `metrics/cm5-fastedge-runs-v50-trusted-slab-rows-verify`.
- Result:
  - Both case labels used the same edited binary because V50 was not env-gated. This artifact is therefore not a valid same-binary old-vs-new A/B.
  - The edited binary preserved detections in both labels: 1366 / 1366.
  - Observed same-code p95s were `v45_default` 1.807923 ms and `v50_trusted_slab_rows` 1.831410 ms, which should be treated as run noise/edited-code sanity only, not as a real comparison.
- Decision:
  - Reject. The code did not have proper A/B gating, so it cannot be promoted from this evidence.
  - Code was reverted. V45 remains current baseline.

## Rejected V51 - trusted row-label offsets after slab bitset emit

- Status: rejected; code reverted.
- Artifact:
  - `metrics/cm5-fastedge-runs-v51-trusted-label-offsets/20260707T164211Z_e6f8e2257853_551ff78acecb_5e622e3b5de1/`
- Code shape:
  - Start from promoted `V45`.
  - Add env gate `FASTEDGE_DIRECT_TRUST_ROW_LABEL_OFFSETS=1`.
  - In the slab bitset branch of `ThresholdActiveCellBandEntryRunLabeler::build_label_streaming_with_events`, use direct `row_offsets[row_index]` / `row_offsets[row_index + 1]` after emit instead of repeated `get().unwrap_or().min()` clamps.
  - Keep the old clamp path when the env gate is off, so `v45_default` and `v51_trusted_label_offsets` are a real same-binary CM5 A/B.
- Why testing:
  - V48 measured `trace_publish_row_label` p95 around 0.097153 ms. This is smaller than row emit but still a reachable late-stage target.
  - The emitter should have just populated `row_offsets` for this band; repeatedly defensive lookup/clamp work in the immediate label loop is probably redundant.
  - This targets label-loop overhead without changing emitted runs or decode behavior.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v51_trusted_label_offsets:FASTEDGE_DIRECT_TRUST_ROW_LABEL_OFFSETS=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v51-trusted-label-offsets --allow-fail`
  - If promising and detections stay at least 1366, verify with three repeats under `metrics/cm5-fastedge-runs-v51-trusted-label-offsets-verify`.
- Result:
  - Proper same-binary A/B: `v45_default` ran with the gate off; `v51_trusted_label_offsets` ran with `FASTEDGE_DIRECT_TRUST_ROW_LABEL_OFFSETS=1`.
  - `v45_default`: 1366 detections, `detect_wall` p95 2.029795 ms.
  - `v51_trusted_label_offsets`: 1366 detections, `detect_wall` p95 2.146111 ms.
  - Relevant stages did not improve enough to justify the risk: `mask_p95` 0.373614 -> 0.362438 ms, `roi_p95` 0.191915 -> 0.189933 ms, `decode_p95` 0.365252 -> 0.373129 ms, total p95 worsened.
- Decision:
  - Reject. The gated path preserved detections but worsened same-run CM5 p95.
  - Code was reverted. V45 remains current baseline.

## Rejected V52 - slab bitset fast drain branch hoist

- Status: rejected; code reverted.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v52-drain-hoist/20260707T164834Z_e6f8e2257853_019b5b30d0e6_c84140d79cc4/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v52-drain-hoist-verify/20260707T164847Z_e6f8e2257853_019b5b30d0e6_c84140d79cc4/`
- Code shape:
  - Start from promoted `V45`.
  - Add env gate `FASTEDGE_DIRECT_SLAB_BITSET_DRAIN_HOIST=1`.
  - In `emit_threshold_active_cell_slab_bitset_run_entries`, specialize the current default drain mode when `dirty_scan=false`, `nonzero_row_scan=false`, `scan_all_rows=true`, and `fast_scan=true`.
  - The specialized path keeps the same `scan_slab_bitset_row_into_runs_fast` and `flush_pending_component_run_entry` calls, but hoists the drain-mode branch out of the per-row loop.
  - Keep the existing drain loop when the env gate is off or when the bitset scan mode differs, so `v45_default` and `v52_drain_hoist` are a real same-binary A/B.
- Why testing:
  - V48 showed row emit is the largest accounted publish child.
  - The active V45 bitset drain loop checks dirty/nonzero/scan-all/fast mode for every slab row even though the defaults select one mode for the whole emitter call.
  - This targets branch/control overhead in the row-drain portion without changing emitted bitsets or downstream decode.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v52_drain_hoist:FASTEDGE_DIRECT_SLAB_BITSET_DRAIN_HOIST=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v52-drain-hoist --allow-fail`
  - If promising and detections stay at least 1366, verify with three repeats under `metrics/cm5-fastedge-runs-v52-drain-hoist-verify`.
- Result:
  - One-run matrix was promising:
    - `v45_default`: 1366 detections, `detect_wall` p95 1.906093 ms.
    - `v52_drain_hoist`: 1366 detections, `detect_wall` p95 1.811526 ms.
  - Three-run verification preserved detections but did not hold the speed win:
    - `v45_default`: 1366 detections each, p95 2.197966 / 2.167370 / 1.964377 ms, average 2.109904 ms.
    - `v52_drain_hoist`: 1366 detections each, p95 2.669216 / 1.980144 / 1.837213 ms, average 2.162191 ms.
- Decision:
  - Reject. The gated path preserved detections but lost three-run average p95 and produced a worse r01 tail.
  - Code was reverted. V45 remains current baseline.

## Rejected V53 - two-range row-offset append resize

- Status: rejected; code reverted.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v53-join-offsets-resize/20260707T165319Z_e6f8e2257853_a77ad6ead0d8_1b7ccac581bb/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v53-join-offsets-resize-verify/20260707T165333Z_e6f8e2257853_a77ad6ead0d8_1b7ccac581bb/`
- Code shape:
  - Start from promoted `V45`.
  - Add env gate `FASTEDGE_DIRECT_JOIN_OFFSETS_RESIZE=1`.
  - In `append_joined_bottom_row_offsets`, use a resize-once/fill-slice variant for the bottom row-offset tail instead of `reserve` plus repeated `push`.
  - Keep existing behavior when the env gate is off, so `v45_default` and `v53_join_offsets_resize` are a real same-binary CM5 A/B.
  - Add a unit test comparing the legacy append shape and resize append shape for normal, short-bottom, and empty-bottom offset cases.
- Why testing:
  - The two-range join is active after trace publish in the regular detector path.
  - Boundary/final join work is smaller than row emit, but allocator or push-loop jitter can still affect p95 tails on the CM5.
  - This is a small, behavior-preserving downstream cleanup; it should not affect mask, CC, quads, or decode semantics.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v53_join_offsets_resize:FASTEDGE_DIRECT_JOIN_OFFSETS_RESIZE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v53-join-offsets-resize --allow-fail`
  - If promising and detections stay at least 1366, verify with three repeats under `metrics/cm5-fastedge-runs-v53-join-offsets-resize-verify`.
- Result:
  - One-run matrix was promising:
    - `v45_default`: 1366 detections, `detect_wall` p95 1.985649 ms.
    - `v53_join_offsets_resize`: 1366 detections, `detect_wall` p95 1.787375 ms.
  - Three-run verification preserved detections but did not give a meaningful/stable win:
    - `v45_default`: 1366 detections each, p95 2.143687 / 2.163551 / 1.878620 ms, average 2.061953 ms, worst 2.163551 ms.
    - `v53_join_offsets_resize`: 1366 detections each, p95 1.876885 / 2.271923 / 1.965167 ms, average 2.037992 ms, worst 2.271923 ms.
  - The direct target stage was too small to explain the total p95 movement:
    - `trace_join` p95 for V45 verify: 0.027723 / 0.044698 / 0.029443 ms.
    - `trace_join` p95 for V53 verify: 0.024933 / 0.034574 / 0.040075 ms.
- Decision:
  - Reject. Average p95 improved only about 0.024 ms, worst-repeat p95 got worse, and the direct stage is too small/noisy for promotion.
  - Code and test were reverted. V45 remains current baseline.

## Rejected V54 - current-baseline fixed split balance retest

- Status: rejected env diagnostic.
- Artifact:
  - `metrics/cm5-fastedge-runs-v54-split-balance-current/20260707T165711Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Code shape:
  - Start from promoted `V45`.
  - No code changes.
  - Test fixed two-range split positions with `FASTEDGE_DIRECT_SPLIT_NUM=45`, `50`, and `55` against default `60` while keeping `FASTEDGE_DIRECT_SPLIT_DEN=100`.
- Why testing:
  - V48 still shows per-side row emit imbalance on V45-era code, with top row emit often heavier than bottom.
  - V8 tested split balance and rejected it, but that was before the V42 slab bitset row emitter and V45 decode/fallback baseline.
  - This is a cheap current-baseline retest before writing more row-emitter code.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v54_split45:FASTEDGE_DIRECT_SPLIT_NUM=45' --case 'v54_split50:FASTEDGE_DIRECT_SPLIT_NUM=50' --case 'v54_split55:FASTEDGE_DIRECT_SPLIT_NUM=55' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v54-split-balance-current --allow-fail`
  - If one split preserves 1366 detections and beats same-run V45 clearly, verify with three repeats under a versioned `v54` verify artifact.
- Result:
  - `v45_default`: 1366 detections, `detect_wall` p95 1.829550 ms.
  - `v54_split45`: 1366 detections, `detect_wall` p95 2.131640 ms.
  - `v54_split50`: 1366 detections, `detect_wall` p95 1.821982 ms.
  - `v54_split55`: 1366 detections, `detect_wall` p95 3.007037 ms.
- Decision:
  - Reject. `split50` was only about 0.008 ms better in one run, too small to verify or promote, and `split45`/`split55` were clearly worse.
  - Keep the V45 default split at 60/100.

## Rejected V55 - current-baseline active-cell auto-group retest

- Status: rejected env diagnostic.
- Matrix artifact:
  - `metrics/cm5-fastedge-runs-v55-autogroup-current/20260707T165847Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Three-run verification artifact:
  - `metrics/cm5-fastedge-runs-v55-autogroup8-verify/20260707T165900Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
- Code shape:
  - Start from promoted `V45`.
  - No code changes.
  - Test `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=0`, `4`, and `8` against default `6`.
- Why testing:
  - V48 emit profile shows a large number of single partial dispatches: `trace_emit_dispatch_single_partial` p95 957.950 and max 1529.
  - Auto-group max affects how adjacent compatible active cells are grouped before bitmask reads, which directly targets row emit work.
  - V5 tested autogroup8 before the V42/V45 baseline and rejected baking it; this retests only as a current-baseline env matrix before any code work.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v55_autogroup0:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=0' --case 'v55_autogroup4:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=4' --case 'v55_autogroup8:EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=8' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v55-autogroup-current --allow-fail`
  - If one case preserves 1366 detections and clearly beats same-run V45, verify with three repeats under a versioned `v55` verify artifact.
- Result:
  - Matrix:
    - `v45_default`: 1366 detections, `detect_wall` p95 2.062666 ms.
    - `v55_autogroup0`: 1366 detections, `detect_wall` p95 2.030122 ms.
    - `v55_autogroup4`: 1366 detections, `detect_wall` p95 2.070303 ms.
    - `v55_autogroup8`: 1366 detections, `detect_wall` p95 1.786462 ms.
  - Three-run verification of autogroup8 did not hold:
    - `v45_default`: 1366 detections each, p95 1.846711 / 1.806288 / 1.809147 ms, average 1.820715 ms.
    - `v55_autogroup8`: 1366 detections each, p95 1.947919 / 1.819754 / 2.052370 ms, average 1.940014 ms.
- Decision:
  - Reject. Autogroup8 had a strong one-run result but failed three-run verification on the current V45 baseline.
  - Keep default `EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX=6`.

## V56 rejected - slab bitset clean-write path

- Status: rejected code probe; code reverted to V45 baseline.
- Code shape:
  - Start from promoted `V45`.
  - Add env gate `FASTEDGE_DIRECT_SLAB_BITSET_CLEAN_WRITE=1`.
  - In `emit_threshold_active_cell_slab_bitset_run_entries`, when the existing bitset dirty scan and nonzero-row scan modes are both off, use write paths that do not check/update dirty-word or nonzero-row bookkeeping inside every row/cell write.
  - Keep existing behavior when the gate is off or either bookkeeping mode is enabled, so `v45_default` and `v56_clean_write` are a real same-binary CM5 A/B.
- Why testing:
  - V45 defaults have `FASTEDGE_DIRECT_SLAB_BITSET_DIRTY_SCAN=0` and `FASTEDGE_DIRECT_SLAB_BITSET_NONZERO_ROWS=0`.
  - The hot bitset emitter still checks those disabled modes after each full-cell/grouped/partial bit write.
  - V48 shows row emit is the largest accounted publish child, and the emit profile shows many thousands of bitmask writes per frame, so removing repeated dead bookkeeping branches is a real row-emitter structural probe.
- CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v56_clean_write:FASTEDGE_DIRECT_SLAB_BITSET_CLEAN_WRITE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v56-clean-write --allow-fail`
  - Three-repeat verification under `metrics/cm5-fastedge-runs-v56-clean-write-verify`.
  - Follow-up three-repeat verification under `metrics/cm5-fastedge-runs-v56-clean-write-verify2`.
- Result:
  - Matrix artifact:
    - `metrics/cm5-fastedge-runs-v56-clean-write/20260707T170608Z_e6f8e2257853_e6ad7419e429_647a77343704/`
    - `v45_default`: 1366 detections, `detect_wall` p95 1.936784 ms.
    - `v56_clean_write`: 1366 detections, `detect_wall` p95 1.913398 ms.
  - Verify artifact:
    - `metrics/cm5-fastedge-runs-v56-clean-write-verify/20260707T170621Z_e6f8e2257853_e6ad7419e429_647a77343704/`
    - `v45_default`: 1366 detections each, p95 2.027431 / 1.975511 / 2.159213 ms, average 2.054052 ms, worst 2.159213 ms.
    - `v56_clean_write`: 1366 detections each, p95 2.181858 / 1.918299 / 1.814676 ms, average 1.971611 ms, worst 2.181858 ms.
  - Verify2 artifact:
    - `metrics/cm5-fastedge-runs-v56-clean-write-verify2/20260707T170653Z_e6f8e2257853_e6ad7419e429_647a77343704/`
    - `v45_default`: 1366 detections each, p95 1.779684 / 1.865264 / 1.828615 ms, average 1.824521 ms.
    - `v56_clean_write`: 1366 detections each, p95 2.890200 / 2.013942 / 2.405550 ms, average 2.436564 ms.
- Decision:
  - Reject. The one-run matrix was slightly faster, but repeated verification was unstable and the second verification was clearly slower.
  - The env gate and branch-split code were removed; V45 remains the promoted baseline.

## V57 rejected - slab bitset band word-window drain

- Status: rejected code probe; superseded by V58 endpoint-window variant.
- Code shape:
  - Start from promoted `V45`.
  - Add env gate `FASTEDGE_DIRECT_SLAB_BITSET_BAND_WORD_WINDOW=1`.
  - In `emit_threshold_active_cell_slab_bitset_run_entries`, compute a slab-level active word range from clamped `active_cells` x-bounds.
  - In the default non-dirty/nonzero drain path, scan only `row_words[min_word..max_word]` and pass `first_word_index=min_word` into the existing slab bitset scanners.
  - Leave dirty-scan and nonzero-row scan modes unchanged.
- Why testing:
  - V45 default slab bitset drain scans every word of every emitted slab row.
  - All writes in this emitter are bounded by active cell x-ranges, so words outside the union envelope should remain zero for the slab.
  - This attacks real scan work in the row emitter, unlike V56's dead-branch split.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v57_band_word_window:FASTEDGE_DIRECT_SLAB_BITSET_BAND_WORD_WINDOW=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v57-band-word-window --allow-fail`
  - If promising and detections stay at least 1366, verify with three repeats under `metrics/cm5-fastedge-runs-v57-band-word-window-verify`.
- Result:
  - Local smoke:
    - Default and V57 both reported 1366 detections on `testing/aruco16h5_webcam_cases/manifest.csv`.
    - `detections_all.csv` was byte-identical after fixing grouped follower coverage.
  - Matrix artifact:
    - `metrics/cm5-fastedge-runs-v57-band-word-window/20260707T171839Z_e6f8e2257853_2ddb39837f24_83c6d4399329/`
    - `v45_default`: 1366 detections, `detect_wall` p95 2.262003 ms.
    - `v57_band_word_window`: 1366 detections, `detect_wall` p95 2.055406 ms.
  - Verify artifact:
    - `metrics/cm5-fastedge-runs-v57-band-word-window-verify/20260707T171904Z_e6f8e2257853_2ddb39837f24_83c6d4399329/`
    - `v45_default`: 1366 detections each, p95 1.946472 / 1.861778 / 1.904164 ms, average 1.904138 ms, worst 1.946472 ms.
    - `v57_band_word_window`: 1366 detections each, p95 2.168389 / 1.817727 / 1.819738 ms, average 1.935285 ms, worst 2.168389 ms.
  - Stage p95 average in verification:
    - `emit_trace_cc_runs`: V45 0.998957 ms, V57 1.058155 ms.
    - `trace_publish`: V45 0.668393 ms, V57 0.691380 ms.
- Decision:
  - Reject. The one-run matrix was faster, but three-repeat verification did not hold and the intended row-stage work got worse on average.
  - The correctness fix for grouped follower coverage is kept in spirit for V58, but the V57 gate/name is not promoted.

## V58 rejected - slab bitset endpoint word-window drain

- Status: rejected code probe; code reverted to V45 baseline.
- Code shape:
  - Start from promoted `V45` plus the V57 correctness lesson.
  - Replace V57's full active-cell scan with an endpoint-derived window using the first and last valid active cells in the already-x-ordered band.
  - Add env gate `FASTEDGE_DIRECT_SLAB_BITSET_ENDPOINT_WORD_WINDOW=1`.
  - In the default non-dirty/nonzero drain path, scan only `row_words[min_word..max_word]` and pass `first_word_index=min_word` into the existing slab bitset scanners.
- Why testing:
  - V57's idea was locally correct but likely paid an extra per-band scan over `active_cells`.
  - The selector emits cells in increasing x order for each band, and the grouper preserves that order while marking followers with `group_len=0`.
  - Endpoint windowing should keep the same drain work reduction without V57's O(active_cells) window computation.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v58_endpoint_word_window:FASTEDGE_DIRECT_SLAB_BITSET_ENDPOINT_WORD_WINDOW=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v58-endpoint-word-window --allow-fail`
  - If promising and detections stay at least 1366, verify with three repeats under `metrics/cm5-fastedge-runs-v58-endpoint-word-window-verify`.
- Result:
  - Local smoke:
    - V58 reported 1366 detections on `testing/aruco16h5_webcam_cases/manifest.csv`.
    - `detections_all.csv` was byte-identical to the saved local default smoke.
  - Matrix artifact:
    - `metrics/cm5-fastedge-runs-v58-endpoint-word-window/20260707T172310Z_e6f8e2257853_3498a6f8850e_1290da052384/`
    - `v45_default`: 1366 detections, `detect_wall` p95 2.208722 ms.
    - `v58_endpoint_word_window`: 1366 detections, `detect_wall` p95 1.850830 ms.
  - Verify artifact:
    - `metrics/cm5-fastedge-runs-v58-endpoint-word-window-verify/20260707T172326Z_e6f8e2257853_3498a6f8850e_1290da052384/`
    - `v45_default`: 1366 detections each, p95 2.015265 / 1.825042 / 1.860191 ms, average 1.900166 ms, worst 2.015265 ms.
    - `v58_endpoint_word_window`: 1366 detections each, p95 1.790230 / 1.983432 / 1.941596 ms, average 1.905086 ms, worst 1.983432 ms.
  - Stage p95 average in verification:
    - `emit_trace_cc_runs`: V45 0.968398 ms, V58 1.044224 ms.
    - `trace_publish`: V45 0.652376 ms, V58 0.682992 ms.
    - `decode_post`: V45 0.386695 ms, V58 0.379621 ms.
- Decision:
  - Reject. The one-run matrix was faster and worst verify p95 improved slightly, but the three-repeat average did not improve and the targeted emit/publish stages got worse.
  - Endpoint/window drain code, env gate, and helper tests were removed; V45 remains the promoted baseline.

## V59 diagnostic - V45 row-stage/detail attribution refresh

- Status: completed diagnostic.
- Code shape:
  - No code change from promoted `V45`.
  - Run current V45 with row-stage profiling and detail emit counters.
- Why testing:
  - V57 and V58 both preserved detections but failed three-repeat CM5 verification.
  - Those probes made `emit_trace_cc_runs` and `trace_publish` worse on average, so the next probe needs fresh attribution of the current default row-stage work.
  - Normal timing leaves `trace_publish_row_emit`, `trace_publish_row_label`, and publish unaccounted children at zero unless `FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1`.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v59_rowstage:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1' --case 'v59_rowstage_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v59-rowstage-refresh --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v59-rowstage-refresh/20260707T172751Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
  - All cases kept 1366 detections.
  - `v59_rowstage` stage p95:
    - `detect_wall` 1.894390 ms.
    - `emit_trace_cc_runs` 1.020454 ms.
    - `trace_publish` 0.665992 ms.
    - `trace_publish_select` 0.049622 ms.
    - `trace_publish_row_emit` 0.365557 ms.
    - `trace_publish_row_label` 0.096625 ms.
    - `trace_publish_unaccounted` 0.255107 ms.
    - `decode_post` 0.371183 ms.
  - `v59_rowstage_detail` stage p95:
    - `detect_wall` 1.921656 ms.
    - `emit_trace_cc_runs` 1.039018 ms.
    - `trace_publish` 0.706831 ms.
    - `trace_publish_row_emit` 0.418255 ms.
    - `trace_publish_row_label` 0.095777 ms.
    - `trace_publish_unaccounted` 0.237215 ms.
  - Detail counter totals over 78 frames:
    - `trace_emit_active_cells` 81743.
    - `trace_emit_partial_cells` 74634, versus `trace_emit_full_cells` 7109.
    - `trace_emit_dispatch_single_partial` 39824.
    - `trace_emit_dispatch_pair_same` 16469.
    - `trace_emit_raw_mixed_masks` 529950.
    - `trace_emit_row_runs` 412832.
  - Hottest emit frame in this diagnostic:
    - `j2.gray.raw`: row emit 556.317 us, active cells 2425, mixed masks 17025, row runs 14251.
- Decision:
  - Diagnostic complete. The current hot work is partial-cell thresholding and row-run fanout, not full-cell handling.
  - Full-cell-only shortcuts are unlikely to move enough by themselves because full cells are less than 10% of active cells in this profile.
  - Use V60 to retest the existing partial-cell gates on the current V45 baseline before writing a new bitmask reader patch.

## V60 diagnostic - current-baseline partial-cell hot gate retest

- Status: rejected env diagnostic.
- Code shape:
  - No code change from promoted `V45`.
  - Retest partial-cell gates that target the V59 dominant work:
    - `FASTEDGE_DIRECT_SINGLE8_BITMASK=1`
    - `FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1`
    - both together
- Why testing:
  - V8 rejected these gates on the older V7 baseline, but V45 has the slab bitset row emitter and decode/fallback defaults changed since then.
  - V59 shows `trace_emit_dispatch_single_partial` and `trace_emit_dispatch_pair_same` dominate the emit counter mix.
  - If these are still unstable on current V45, V61 should be a new structural partial-cell probe rather than another gate retest.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v60_single8:FASTEDGE_DIRECT_SINGLE8_BITMASK=1' --case 'v60_unroll_same:FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1' --case 'v60_unroll_single8:FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1,FASTEDGE_DIRECT_SINGLE8_BITMASK=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v60-partial-hot-gates --allow-fail`
  - If any case preserves 1366 detections and clearly improves the target stages, verify with three repeats.
- Result:
  - Matrix artifact:
    - `metrics/cm5-fastedge-runs-v60-partial-hot-gates/20260707T173111Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
  - All matrix cases kept 1366 detections and `detections_all.csv` matched default.
  - Matrix `detect_wall` p95:
    - `v45_default`: 1.834922 ms.
    - `v60_single8`: 2.014117 ms.
    - `v60_unroll_same`: 1.887670 ms.
    - `v60_unroll_single8`: 1.818269 ms.
  - Matrix target stage p95:
    - `emit_trace_cc_runs`: default 0.938284 ms, single8 1.071087 ms, unroll_same 0.952579 ms, combo 0.950241 ms.
    - `trace_publish`: default 0.636549 ms, single8 0.652776 ms, unroll_same 0.602285 ms, combo 0.633205 ms.
  - Verification artifact:
    - `metrics/cm5-fastedge-runs-v60-unroll-single8-verify/20260707T173139Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
  - Three-repeat verification:
    - `v45_default`: 1366 detections each, p95 1.914246 / 1.982740 / 1.842419 ms, average 1.913135 ms, worst 1.982740 ms.
    - `v60_unroll_single8`: 1366 detections each, p95 2.214809 / 1.837069 / 1.840120 ms, average 1.963999 ms, worst 2.214809 ms.
- Decision:
  - Reject. The combo had a tiny one-repeat wall p95 improvement but did not improve the row emit stage and failed three-repeat verification.
  - Do not promote `FASTEDGE_DIRECT_SINGLE8_BITMASK=1`, `FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS=1`, or their combo on V45.
  - V61 should be a new structural probe, not another single8/unroll retest.

## V61 rejected - scalar single8 slab-bitset writer

- Status: rejected code probe; code reverted to `V45`.
- Code shape:
  - Start from promoted `V45`.
  - Add a new env-gated slab-bitset-only path for 8-pixel single partial active cells.
  - Use `read_bitmask8_scalar` and write directly into the slab bitset with `or_slab_bits`, instead of using the generic `RowThresholdRunMarker::mark` callback path.
  - Keep the older `FASTEDGE_DIRECT_SINGLE8_BITMASK=1` path separate because V60 rejected that path on CM5.
- Why testing:
  - V59 showed `trace_emit_dispatch_single_partial` at 39,824 total dispatches across 78 frames.
  - The current default only bypasses the marker path for 16-wide singles; 8-wide singles still pay the generic marker/callback flow.
  - This is intentionally narrower than V60: scalar 8-bit reads only, no 16-byte NEON load for single8 cells.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v61_scalar_single8_slab:FASTEDGE_DIRECT_SLAB_BITSET_SINGLE8_SCALAR=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v61-scalar-single8-slab --allow-fail`
  - If detections stay at 1366 and `emit_trace_cc_runs`/`detect_wall` improve, verify with three repeats under `metrics/cm5-fastedge-runs-v61-scalar-single8-slab-verify`.
- Result:
  - Local smoke:
    - Default and V61 both reported 1366 detections on `testing/aruco16h5_webcam_cases/manifest.csv`.
    - `detections_all.csv` was byte-identical.
  - Matrix artifact:
    - `metrics/cm5-fastedge-runs-v61-scalar-single8-slab/20260707T174016Z_e6f8e2257853_994da13944c3_8ba5c38bc26b/`
    - `v45_default`: 1366 detections, `detect_wall` p95 2.036343 ms, max 2.453223 ms.
    - `v61_scalar_single8_slab`: 1366 detections, `detect_wall` p95 1.990817 ms, max 4.938797 ms.
  - Verification artifact:
    - `metrics/cm5-fastedge-runs-v61-scalar-single8-slab-verify/20260707T174031Z_e6f8e2257853_994da13944c3_8ba5c38bc26b/`
    - `v45_default`: 1366 detections each, p95 1.824005 / 1.982558 / 1.812877 ms, average 1.873147 ms, worst 1.982558 ms.
    - `v61_scalar_single8_slab`: 1366 detections each, p95 1.819786 / 1.878873 / 2.006334 ms, average 1.901664 ms, worst 2.006334 ms.
- Decision:
  - Reject. The one-repeat p95 improved slightly, but the three-repeat p95 average and worst p95 both got worse.
  - Do not promote `FASTEDGE_DIRECT_SLAB_BITSET_SINGLE8_SCALAR=1`.

## V62 diagnostic - current-baseline row-stage attribution

- Status: completed diagnostic; no code change.
- Code shape:
  - Use promoted `V45` code after reverting V61.
  - Enable row-stage and emit-detail instrumentation only through env gates.
- Why testing:
  - V61 confirmed that a narrow single8 shortcut does not move p95.
  - Latest CM5 verification still shows the largest regular-path p95 buckets as `emit_trace_cc_runs`, `trace_publish`, `mask_prep`, and `decode_post`.
  - Normal timing leaves `trace_publish` child stages at zero, so the next code probe needs fresh child attribution from the current baseline.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v62_rowstage_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v62-rowstage-attribution --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v62-rowstage-attribution/20260707T174325Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
  - Both cases preserved 1366 detections.
  - `v45_default`: `detect_wall` p95 2.295891 ms, max 4.543019 ms. This run had a large default outlier, so use it as a same-artifact baseline only.
  - `v62_rowstage_detail`: `detect_wall` p95 1.924103 ms, max 2.277648 ms.
  - Key `v62_rowstage_detail` stage p95:
    - `mask_prep`: 0.393168 ms.
    - `emit_trace_cc_runs`: 1.038892 ms.
    - `trace_publish`: 0.711565 ms.
    - `trace_publish_select`: 0.049464 ms.
    - `trace_publish_row_emit`: 0.427078 ms.
    - `trace_publish_row_label`: 0.095253 ms.
    - `trace_publish_unaccounted`: 0.233126 ms.
    - `decode_post`: 0.371770 ms.
    - `final_postprocess`: 0.110627 ms.
  - Key `v62_rowstage_detail` work-stat p95:
    - `trace_emit_active_cells`: 2071.600.
    - `trace_emit_partial_cells`: 1952.200.
    - `trace_emit_dispatch_pair_same`: 469.050.
    - `trace_emit_dispatch_single_partial`: 957.950.
    - `trace_emit_raw_mixed_masks`: 12500.050.
    - `trace_emit_row_runs`: 9618.800.
- Decision:
  - Diagnostic complete. The next code version should target row-run fanout and/or publish row emission. Single-pixel-read shortcuts are not enough after V60/V61.

## V63 rejected - slab-bitset trusted gray rows

- Status: rejected code probe; code reverted to `V45`.
- Code shape:
  - Start from promoted `V45`.
  - Add env gate `FASTEDGE_DIRECT_SLAB_BITSET_TRUSTED_ROWS=1`.
  - In `emit_threshold_active_cell_slab_bitset_run_entries`, validate the gray row range once with `validate_slab_gray_rows`.
  - When the gate is enabled, use direct `y * width` row bases / `slab_gray_row` instead of repeated `saturating_mul` plus explicit bounds checks inside grouped and single partial row loops.
- Why testing:
  - V62 showed `emit_trace_cc_runs` p95 1.038892 ms and the bitset emitter is still doing per-row validation inside hot partial-cell loops.
  - The non-bitset slab emitter already uses this shape.
  - This does not repeat the rejected V60/V61 pixel-read probes.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v63_trusted_rows:FASTEDGE_DIRECT_SLAB_BITSET_TRUSTED_ROWS=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v63-trusted-rows --allow-fail`
  - If detections stay at 1366 and the one-repeat result improves, verify with three repeats under `metrics/cm5-fastedge-runs-v63-trusted-rows-verify`.
- Result:
  - Local smoke:
    - Default and V63 both reported 1366 detections on `testing/aruco16h5_webcam_cases/manifest.csv`.
    - `detections_all.csv` was byte-identical.
  - Matrix artifact:
    - `metrics/cm5-fastedge-runs-v63-trusted-rows/20260707T174708Z_e6f8e2257853_18115e2cc9a2_e64ff664f781/`
    - `v45_default`: 1366 detections, `detect_wall` p95 2.128467 ms, max 4.922500 ms.
    - `v63_trusted_rows`: 1366 detections, `detect_wall` p95 1.821260 ms, max 2.301315 ms.
  - Verification artifact:
    - `metrics/cm5-fastedge-runs-v63-trusted-rows-verify/20260707T174720Z_e6f8e2257853_18115e2cc9a2_e64ff664f781/`
    - `v45_default`: 1366 detections each, p95 1.838403 / 1.876173 / 1.903779 ms, average 1.872785 ms, worst 1.903779 ms.
    - `v63_trusted_rows`: 1366 detections each, p95 1.835962 / 1.912178 / 1.879139 ms, average 1.875760 ms, worst 1.912178 ms.
- Decision:
  - Reject. The one-repeat p95 looked promising, but three-repeat verification was flat/slightly worse on average and worse on worst p95.
  - Do not promote `FASTEDGE_DIRECT_SLAB_BITSET_TRUSTED_ROWS=1`.

## V64 diagnostic - slab-bitset hybrid cutoff sweep

- Status: completed env diagnostic; no code change.
- Code shape:
  - Use promoted `V45` code after reverting V63.
  - Sweep `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` values.
  - Current default is 64, which routes small-active-cell bands through the row-vector slab path instead of the slab-bitset path.
- Why testing:
  - V62 showed `trace_publish_row_emit` p95 0.427078 ms and `trace_emit_row_runs` p95 9618.800.
  - The row-vector slab path can still do per-row pending appends for small-but-tall fragmented bands.
  - This tests whether forcing more bands through the bitset path reduces row-run fanout/publish work without writing a new scanner yet.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v64_hybrid0:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --case 'v64_hybrid16:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=16' --case 'v64_hybrid32:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32' --case 'v64_hybrid64:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=64' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v64-hybrid-cutoff --allow-fail`
  - If any non-default value preserves 1366 detections and improves p95/stages, verify with three repeats.
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v64-hybrid-cutoff/20260707T175019Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
  - All cases preserved 1366 detections.
  - `detect_wall` p95:
    - `v45_default`: 2.274113 ms.
    - `v64_hybrid0`: 1.978439 ms.
    - `v64_hybrid16`: 1.930820 ms.
    - `v64_hybrid32`: 1.992087 ms.
    - `v64_hybrid64`: 1.893115 ms.
  - Key stage p95:
    - `emit_trace_cc_runs`: default 1.202045 ms, hybrid0 1.055609 ms, hybrid16 1.088502 ms, hybrid32 1.176790 ms, hybrid64 1.035788 ms.
    - `trace_publish`: default 0.795372 ms, hybrid0 0.762684 ms, hybrid16 0.722791 ms, hybrid32 0.792698 ms, hybrid64 0.633418 ms.
    - `decode_post`: default 0.393406 ms, hybrid0 0.394416 ms, hybrid16 0.399203 ms, hybrid32 0.372213 ms, hybrid64 0.387889 ms.
- Decision:
  - Diagnostic complete. The best one-repeat case is `hybrid64`, which is already the V45 default value.
  - Do not change `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS`.
  - Next code probe should target bitset scan/run fanout or add row-emit substage instrumentation.

## V65 rejected - slab-bitset merge-gap1 scanner

- Status: rejected code probe; code reverted to `V45`.
- Code shape:
  - Start from promoted `V45`.
  - Add env gate `FASTEDGE_DIRECT_SLAB_BITSET_GAP1_SCAN=1`.
  - Add a specialized `scan_slab_bitset_row_into_runs_gap1_fast` for the default `FASTEDGE_DIRECT_RUN_MERGE_GAP=1` case.
  - Keep pending span state as local integer start/end values and push only finalized merged spans, avoiding the generic `Option`/`saturating_add` helper on every raw word span.
- Why testing:
  - V62 showed `trace_emit_row_runs` p95 9618.800 and `trace_publish_row_emit` p95 0.427078 ms.
  - V64 showed changing the bitset/row-slab hybrid cutoff does not beat the current default.
  - The scanner is directly on row-run fanout and does not repeat rejected V60/V61/V63 pixel-read/bounds probes.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v65_gap1_scan:FASTEDGE_DIRECT_SLAB_BITSET_GAP1_SCAN=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v65-gap1-scan --allow-fail`
  - If local detections match and CM5 p95/stages improve, verify with three repeats under `metrics/cm5-fastedge-runs-v65-gap1-scan-verify`.
- Result:
  - Local smoke:
    - Default and V65 both reported 1366 detections on `testing/aruco16h5_webcam_cases/manifest.csv`.
    - `detections_all.csv` was byte-identical.
  - Matrix artifact:
    - `metrics/cm5-fastedge-runs-v65-gap1-scan/20260707T175446Z_e6f8e2257853_44dfa9ce559f_a74587321a3d/`
    - `v45_default`: 1366 detections, `detect_wall` p95 1.905985 ms, max 3.848167 ms.
    - `v65_gap1_scan`: 1366 detections, `detect_wall` p95 1.810197 ms, max 2.485407 ms.
  - Verification artifact:
    - `metrics/cm5-fastedge-runs-v65-gap1-scan-verify/20260707T175510Z_e6f8e2257853_44dfa9ce559f_a74587321a3d/`
    - `v45_default`: 1366 detections each, p95 1.968453 / 1.868418 / 2.168483 ms, average 2.001785 ms, worst 2.168483 ms.
    - `v65_gap1_scan`: 1366 detections each, p95 1.861116 / 1.847475 / 2.503565 ms, average 2.070719 ms, worst 2.503565 ms.
- Decision:
  - Reject. The one-repeat p95 improved, but three-repeat verification regressed average and worst p95 due to a large third-run outlier.
  - Do not promote `FASTEDGE_DIRECT_SLAB_BITSET_GAP1_SCAN=1`.

## V66 diagnostic - one-thread tail diagnostic

- Status: completed env diagnostic; no code change.
- Code shape:
  - Use promoted `V45` code after reverting V65.
  - Run the regular detector on CM5 with `--threads 1`.
- Why testing:
  - Several recent probes showed promising one-repeat speed but failed three-repeat p95 because of outliers.
  - V62 showed `trace_publish_unaccounted` can be non-trivial, and the publish explorer noted that part of this bucket can hide Rayon join/wait/scheduling cost.
  - The goal allows at most two threads and says fewer threads are preferable if timing holds.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v66_v45_threads1:' --repeats 3 --threads 1 --no-baseline --out metrics/cm5-fastedge-runs-v66-v45-threads1 --allow-fail`
  - Compare against recent two-thread V45 verification runs; this is diagnostic only unless it clearly improves p95 while preserving 1366 detections.
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v66-v45-threads1/20260707T175750Z_e6f8e2257853_b24d49cde416_80165d0fe57e/`
  - All three runs preserved 1366 detections.
  - `detect_wall` p95:
    - `v66_v45_threads1_r01`: 2.212247 ms.
    - `v66_v45_threads1_r02`: 2.124555 ms.
    - `v66_v45_threads1_r03`: 2.116632 ms.
    - Average: 2.151145 ms, worst 2.212247 ms.
  - Key stage p95 ranges:
    - `mask_prep`: 0.366630 / 0.386735 / 0.375308 ms.
    - `decode_post`: 0.382263 / 0.409217 / 0.384280 ms.
    - `final_postprocess`: 0.116887 / 0.111837 / 0.112120 ms.
- Decision:
  - Diagnostic complete. One thread is worse than recent two-thread V45 verification, so broad Rayon disablement is not the path.
  - Keep the two-thread default and target row-emit/mask-grid work directly.

## V67 diagnostic - mask-prep grid split instrumentation

- Status: completed instrumentation; no behavior change.
- Code shape:
  - Start from promoted `V45`.
  - Add exported timing fields for regular-grid build, shifted-grid build, and mask-prep unaccounted time.
  - Keep the existing `mask_cell_stats`, `mask_grid_build`, and `mask_emit` fields intact for continuity.
- Why testing:
  - V66 ruled out one-thread broad scheduling as a path.
  - V45/V62/V66 show `mask_prep` is a steady ~0.36-0.40 ms p95 bucket.
  - The mask-prep explorer found that `TraceFastCellGridPrepareCountEmitCleaner` already reports `regular_grid_us` and `shifted_grid_us`, but the aruco/export layer currently collapses them into `mask_grid_build`.
  - This diagnostic should tell whether the next code probe should specialize the dual 32/16 grid build or focus elsewhere.
- Planned CM5 command shape:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v67_mask_prep_detail:' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v67-mask-prep-detail --allow-fail`
- Result:
  - Artifact:
    - `metrics/cm5-fastedge-runs-v67-mask-prep-detail/20260707T180211Z_e6f8e2257853_239ec1899480_3b2ee3899669/`
  - Preserved 1366 detections.
  - `detect_wall` p95 2.281052 ms, with a noisy max 4.560315 ms. This run is diagnostic, not a speed comparison.
  - New mask-prep p95 split:
    - `mask_prep`: 0.408711 ms.
    - `mask_cell_stats`: 0.251150 ms.
    - `mask_grid_build`: 0.112000 ms.
    - `mask_regular_grid`: 0.056000 ms.
    - `mask_shifted_grid`: 0.056000 ms.
    - `mask_emit`: 0.000000 ms.
    - `mask_prep_unaccounted`: 0.047561 ms.
  - New mask-prep max split:
    - `mask_prep`: 0.594444 ms.
    - `mask_cell_stats`: 0.444000 ms.
    - `mask_grid_build`: 0.118000 ms.
    - `mask_prep_unaccounted`: 0.066074 ms.
- Decision:
  - Diagnostic complete and instrumentation kept.
  - The next mask-prep optimization should target cell16 stats before dual-grid build: p95 cell stats is about 2.2x the combined regular+shifted grid p95.

## V68 rejected - exact-rectangle cell16 stats fast path

- Status: rejected code probe; code reverted back to promoted `V45` plus kept `V67` instrumentation.
- Code shape:
  - Start from promoted `V45` plus kept `V67` instrumentation.
  - Add env gate `FASTEDGE_CELL16_STATS_RECT_FAST=1`.
  - In the aarch64 `fill_cell16_stats_neon` path, specialize exact 16-cell rectangular frames where width and height are divisible by 16 and width is divisible by 64.
  - Store four 16x16 cell stats directly into output arrays, avoiding the generic per-cell-row tail checks, two-cell/tail fallback checks, array return, and small store loop.
- Why testing:
  - V67 showed `mask_cell_stats` p95 0.251150 ms, the largest steady piece of `mask_prep`.
  - Current test frames are exact 16-cell rectangles (`1280x720`, `1280x960`, `640x480`), so the hot regular path should qualify.
  - This attacks measured mask-prep cell stats and does not change downstream detector behavior.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v45_default:' --case 'v68_cell16_rect_fast:FASTEDGE_CELL16_STATS_RECT_FAST=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v68-cell16-rect-fast --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v68-cell16-rect-fast/20260707T180716Z_e6f8e2257853_3c0eb310824e_796686662cb5/`
- Result:
  - Both cases kept 1366 detections.
  - `v45_default` detect p95 2.026796 ms; internal p95 1.991984 ms.
  - `v68_cell16_rect_fast` detect p95 2.071387 ms; internal p95 2.013806 ms.
  - `mask_prep` p95 regressed from 0.386065 ms to 0.499077 ms.
  - `mask_cell_stats` p95 regressed from 0.246450 ms to 0.334000 ms.
  - `decode_post` p95 also moved the wrong way from 0.357890 ms to 0.404050 ms in this run.
- Decision:
  - Reject. The direct-store exact-rectangle NEON stats path worsened the measured target stage and wall timing, so it is not promoted and the code was removed.

## V69 diagnostic - slab bitset emitter timing split

- Status: completed diagnostic instrumentation; no detector behavior change intended.
- Code shape:
  - Start from promoted `V45` plus kept `V67` instrumentation.
  - Add timing splits inside the slab bitset row-run emitter:
    - `trace_slab_clear`: slab clear/resize/reuse setup.
    - `trace_slab_cell_fill`: active-cell threshold work that fills the slab bitset.
    - `trace_slab_scan`: bitset scan-to-row-runs plus row-offset updates.
  - Bubble the split through labeled rowrun range reports, aruco scratch/runtime timing, and `detect_image` CSV/stage summaries.
- Why testing:
  - V62/V64/V68 keep pointing at `emit_trace_cc_runs` / trace publish row emission as a major p95 bucket.
  - Prior code probes were too noisy without knowing whether the cost is slab setup, pixel threshold fill, or run scanning.
  - This should identify the next speed target before we change the algorithm again.
- CM5 commands:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v69_slab_emit_detail:' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v69-slab-emit-detail --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v69_rowstage_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v69-slab-emit-detail-profile --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v69-slab-emit-detail/20260707T182025Z_e6f8e2257853_85deeca9eb92_fa269b267e03/`
  - `metrics/cm5-fastedge-runs-v69-slab-emit-detail-profile/20260707T182103Z_e6f8e2257853_85deeca9eb92_fa269b267e03/`
- Result:
  - Both runs preserved 1366 detections.
  - Non-profile `v69_slab_emit_detail` one-repeat detect p95: 1.823682 ms; internal p95: 1.809137 ms.
  - Profiled `v69_rowstage_detail` one-repeat detect p95: 2.022549 ms; internal p95: 2.005609 ms.
  - Profiled key p95 split:
    - `emit_trace_cc_runs`: 1.113295 ms.
    - `trace_publish`: 0.714678 ms.
    - `trace_publish_select`: 0.052321 ms.
    - `trace_publish_row_emit`: 0.422625 ms.
    - `trace_publish_row_label`: 0.097257 ms.
    - `trace_publish_unaccounted`: 0.220796 ms.
  - New slab bitset split p95:
    - `trace_slab_clear`: 0.000450 ms.
    - `trace_slab_cell_fill`: 0.004558 ms.
    - `trace_slab_scan`: 0.001653 ms.
  - Work p95 from profiled run:
    - `trace_emit_active_cells`: 2071.600.
    - `trace_emit_partial_cells`: 1952.200.
    - `trace_emit_raw_mixed_masks`: 12500.050.
    - `trace_emit_row_runs`: 9618.800.
- Decision:
  - Diagnostic complete. The expensive `trace_publish_row_emit` bucket is not the slab bitset clear/fill/scan path measured here; those are near-zero at p95.
  - Next version should instrument the non-bitset/hybrid slab-row emitter or the two-range publish wrapper around it, because that is where the measured row-emit time is hiding.

## V70 diagnostic - non-bitset slab-row emitter timing split

- Status: completed diagnostic instrumentation; no detector behavior change intended.
- Code shape:
  - Start from promoted `V45` plus kept `V67` and `V69` instrumentation.
  - Reuse the `trace_slab_*` timing fields for the non-bitset slab-row emitter:
    - `trace_slab_clear`: per-row Vec setup/clear/reserve plus pending-row setup.
    - `trace_slab_cell_fill`: active-cell thresholding and run emission into per-row slab buffers.
    - `trace_slab_scan`: pending-run flush, optional support filter, and drain/append into output runs.
- Why testing:
  - V69 showed `trace_publish_row_emit` p95 0.422625 ms, but the bitset slab split was near zero.
  - The remaining likely source is the non-bitset/hybrid slab-row path, especially because V45 uses a hybrid cutoff for small active-cell bands.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v70_rowstage_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v70-nonbitset-slab-detail --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v70-nonbitset-slab-detail/20260707T182331Z_e6f8e2257853_e482077bc2aa_6fcf444b3825/`
- Result:
  - Preserved 1366 detections.
  - Profiled one-repeat detect p95: 2.194746 ms; internal p95: 2.132321 ms.
  - Key p95 split:
    - `emit_trace_cc_runs`: 1.211428 ms.
    - `trace_publish`: 0.798325 ms.
    - `trace_publish_select`: 0.053537 ms.
    - `trace_publish_row_emit`: 0.433528 ms.
    - `trace_publish_row_label`: 0.097055 ms.
    - `trace_publish_unaccounted`: 0.388949 ms.
  - New non-bitset slab split p95:
    - `trace_slab_clear`: 0.006440 ms.
    - `trace_slab_cell_fill`: 0.366072 ms.
    - `trace_slab_scan`: 0.043723 ms.
    - Top side `trace_top_slab_cell_fill`: 0.366072 ms.
    - Bottom side `trace_bottom_slab_cell_fill`: 0.273067 ms.
  - Work p95:
    - `trace_emit_active_cells`: 2071.600.
    - `trace_emit_partial_cells`: 1952.200.
    - `trace_emit_raw_mixed_masks`: 12500.050.
    - `trace_emit_row_runs`: 9618.800.
- Decision:
  - Diagnostic complete. The real row-emitter cost is the non-bitset slab active-cell threshold/fill loop, not setup, drain, or the bitset scanner.
  - Next speed target should attack `trace_slab_cell_fill`: reduce repeated per-active-cell row passes, improve grouping/cutoff reuse, or move more of this work to a better-packed row/bitset path without losing V45 detections.

## V71 rejected - slab bitset hybrid cutoff refresh

- Status: rejected env speed probe; no code change.
- Code shape:
  - Start from promoted `V45` plus kept diagnostic instrumentation through `V70`.
  - Sweep `FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS` to see whether routing more small active-cell bands away from the non-bitset slab fill loop helps.
- Why testing:
  - V70 showed `trace_slab_cell_fill` dominates row emit p95.
  - If the existing bitset path were cheaper for these small bands, lowering the hybrid cutoff would be an immediate low-risk win.
- CM5 commands:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v70_default:' --case 'v71_bitset_all:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=0' --case 'v71_hybrid16:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=16' --case 'v71_hybrid32:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=32' --case 'v71_hybrid48:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=48' --case 'v71_hybrid96:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=96' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v71-hybrid-cutoff-refresh --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v70_default:' --case 'v71_hybrid48:FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS=48' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v71-hybrid48-verify --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v71-hybrid-cutoff-refresh/20260707T182522Z_e6f8e2257853_e482077bc2aa_6fcf444b3825/`
  - `metrics/cm5-fastedge-runs-v71-hybrid48-verify/20260707T182540Z_e6f8e2257853_e482077bc2aa_6fcf444b3825/`
- Result:
  - All cases preserved 1366 detections.
  - One-repeat sweep p95:
    - `v70_default`: 2.008195 ms.
    - `v71_bitset_all`: 1.909445 ms.
    - `v71_hybrid16`: 1.953288 ms.
    - `v71_hybrid32`: 2.042052 ms.
    - `v71_hybrid48`: 1.879942 ms.
    - `v71_hybrid96`: 2.064026 ms.
  - Three-repeat verification:
    - `v70_default` p95: 1.804327 / 1.862365 / 1.864956 ms.
    - `v71_hybrid48` p95: 1.933347 / 1.922038 / 1.947499 ms.
- Decision:
  - Reject. The promising one-repeat `hybrid48` result did not survive verification; it was slower than default in all three repeats.
  - Keep the current hybrid cutoff. The next speed work needs to improve the non-bitset fill loop directly instead of changing the cutoff.

## V72 rejected - row-major fallback versus slab-row fill

- Status: rejected env speed probe; no code change.
- Code shape:
  - Start from promoted `V45` plus kept diagnostic instrumentation through `V70`.
  - Disable slab row emission with `FASTEDGE_DIRECT_SLAB_EMIT_ROWS=0` to force the existing per-row fallback path.
- Why testing:
  - V70 showed the hot work is active-cell threshold/fill inside the non-bitset slab-row emitter.
  - The slab emitter is cell-major: active cell first, then band rows.
  - The fallback is row-major: row first, then active cells.
  - This directly tests whether the current fill loop is expensive because it revisits rows/pixels in a poor order.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v70_default:' --case 'v72_row_major:FASTEDGE_DIRECT_SLAB_EMIT_ROWS=0' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v72-row-major-fallback --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v72-row-major-fallback/20260707T182758Z_e6f8e2257853_e482077bc2aa_6fcf444b3825/`
- Result:
  - Both cases preserved 1366 detections.
  - `v70_default` detect p95: 1.781292 ms.
  - `v72_row_major` detect p95: 2.252547 ms.
  - `v72_row_major` also worsened internal p95 from 1.766519 ms to 2.218422 ms.
- Decision:
  - Reject. The existing row-major fallback is materially slower; the answer is not simply flipping from cell-major slab fill to row-major fallback.

## V73 rejected - lean gap merge controls

- Status: rejected env speed probe; no code change.
- Code shape:
  - Start from promoted `V45` plus kept diagnostic instrumentation through `V70`.
  - Toggle the lean default gap controls that affect merge-gap behavior inside the hot slab fill loop.
- Why testing:
  - V70 showed `trace_slab_cell_fill` is the row-emitter bottleneck.
  - Current defaults enable `FASTEDGE_DIRECT_LEAN_GAP2=1` and `FASTEDGE_DIRECT_LEAN_GAP2_INNER=1`, which can push the lean path to merge gap 2.
  - If the wider gap is not needed for detections, removing it may reduce run merge work and downstream run shape.
- CM5 commands:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v70_default:' --case 'v73_no_gap2:FASTEDGE_DIRECT_LEAN_GAP2=0' --case 'v73_no_gap2_inner:FASTEDGE_DIRECT_LEAN_GAP2_INNER=0' --case 'v73_no_gap2_both:FASTEDGE_DIRECT_LEAN_GAP2=0,FASTEDGE_DIRECT_LEAN_GAP2_INNER=0' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v73-lean-gap --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v70_default:' --case 'v73_no_gap2:FASTEDGE_DIRECT_LEAN_GAP2=0' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v73-no-gap2-verify --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v73-lean-gap/20260707T182839Z_e6f8e2257853_e482077bc2aa_6fcf444b3825/`
  - `metrics/cm5-fastedge-runs-v73-no-gap2-verify/20260707T182852Z_e6f8e2257853_e482077bc2aa_6fcf444b3825/`
- Result:
  - All cases preserved at least 1366 detections.
  - One-repeat sweep p95:
    - `v70_default`: 2.170965 ms.
    - `v73_no_gap2`: 1.829955 ms.
    - `v73_no_gap2_inner`: 1.855916 ms.
    - `v73_no_gap2_both`: 1.951162 ms, with 1366 detections but trace ROI average changed from 21.936 to 22.051.
  - Three-repeat verification:
    - `v70_default` p95: 1.868384 / 1.825281 / 1.919365 ms.
    - `v73_no_gap2` p95: 2.129280 / 2.163133 / 1.827315 ms.
- Decision:
  - Reject. The one-repeat `no_gap2` win did not survive verification and produced two bad p95 tails.
  - Keep current lean gap defaults; improve the fill loop directly instead of changing merge behavior.

## V74 rejected - no-gap-fill bitmask run expansion fast path

- Status: rejected code speed probe; code removed after CM5 run.
- Code shape:
  - Start from promoted `V45` plus kept diagnostic instrumentation through `V70`.
  - Specialize `push_bitmask_component_run_entries` for the hot case where `FASTEDGE_DIRECT_FILL_RUN_GAPS` is off.
  - Preserve pixel counting and pending merge behavior, but avoid the generic `bit_mask_u64(end)` clearing path inside the run-expansion loop.
- Why testing:
  - V70 showed `trace_slab_cell_fill` dominates row emit.
  - V73 rejected changing merge-gap behavior, so the next safe target is reducing overhead inside the per-bitmask run expansion while keeping output identical.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v70_default:' --case 'v74_fast_expand:FASTEDGE_DIRECT_FAST_RUN_EXPAND=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v74-fast-run-expand --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v74-fast-run-expand/20260707T183359Z_e6f8e2257853_07cddf1fee89_688b8bad78b8/`
- Result:
  - Both cases preserved 1366 detections.
  - `v70_default` detect p95: 2.126727 ms; max 3.589055 ms.
  - `v74_fast_expand` detect p95: 2.282522 ms; max 5.756981 ms.
  - `v74_fast_expand` internal p95 was also worse: 2.264944 ms versus 2.066811 ms.
- Decision:
  - Reject. The simpler no-gap clearing loop worsened wall p95 and tail behavior.
  - Remove the env gate and helper; do not promote `FASTEDGE_DIRECT_FAST_RUN_EXPAND`.

## V75 diagnostic - slab cell-fill substage timing split

- Status: completed diagnostic instrumentation; no detector behavior change intended.
- Code shape:
  - Start from promoted `V45` plus kept diagnostics through `V70`.
  - Add substage timing fields under the existing row-stage/detail profile gate:
    - `trace_slab_bit_read`: threshold bitmask reads, including grouped first-row probes.
    - `trace_slab_run_push`: bitmask/full-cell run push and pending merge work.
    - `trace_slab_profile`: emit-profile counter overhead.
    - `trace_slab_cell_fill_unaccounted`: inclusive fill time minus the three substages, exposing grouping/control and marker fallback work.
  - Export aggregate and top/bottom splits through labeled range reports, aruco scratch/runtime timing, `summary.csv`, and `stage_summary.csv`.
- Why testing:
  - V70 proved the hot row-emitter bucket is non-bitset `trace_slab_cell_fill`, but V74 showed guessing inside bitmask run expansion made timing worse.
  - This split identifies whether the next optimization should target threshold reads, run push/merge, profile counters, or the remaining fallback/control work.
- CM5 commands:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v75_slab_fill_detail:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v75-slab-fill-detail --allow-fail`
  - `scripts/cm5-one-pass-detector-test.sh --case 'v75_default:' --repeats 1 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v75-default-sanity --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v75-slab-fill-detail/20260707T184801Z_e6f8e2257853_8c2b2f3dcb6a_7865c761297e/`
  - `metrics/cm5-fastedge-runs-v75-default-sanity/20260707T184831Z_e6f8e2257853_8c2b2f3dcb6a_7865c761297e/`
- Result:
  - Both runs preserved 1366 detections.
  - Profiled V75 detail run:
    - `detect_wall` p95: 5.378918 ms. This is inflated by nested timers and is not a speed comparison.
    - `emit_trace_cc_runs` p95: 4.550543 ms.
    - `trace_publish` p95: 4.298443 ms.
    - `trace_publish_row_emit` p95: 3.600637 ms.
    - `trace_slab_cell_fill` p95: 3.511521 ms.
    - `trace_slab_bit_read` p95: 0.547095 ms.
    - `trace_slab_run_push` p95: 0.500605 ms.
    - `trace_slab_profile` p95: 0.519872 ms.
    - `trace_slab_cell_fill_unaccounted` p95: 1.824795 ms.
    - `trace_slab_scan` p95: 0.037586 ms.
  - Non-profile V75 sanity run:
    - `detect_wall` p95: 2.274499 ms, with 1366 detections.
    - `mask_prep` p95: 0.389688 ms.
    - `emit_trace_cc_runs` p95: 1.386174 ms.
    - `trace_publish` p95: 0.845922 ms.
    - `decode_post` p95: 0.373726 ms.
- Decision:
  - Keep V75 instrumentation for the immediate next diagnostic/optimization pass, but do not treat the profiled wall timing as representative.
  - The measured hot work is not only bit reading or run pushing. The largest remaining sub-bucket is `trace_slab_cell_fill_unaccounted`, which should drive V76.
  - V76 should split or directly attack grouping/control and fallback marker work inside `emit_threshold_active_cell_slab_run_entries`, preferably with lower-overhead counters or a targeted code path rather than more per-operation timers.

## V76 diagnostic - slab fill path counters without nested timers

- Status: completed diagnostic instrumentation; no detector behavior change intended.
- Code shape:
  - Start from V75.
  - Gate the expensive V75 nested substage timers behind `FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS=1`.
  - Keep the V75 timing fields exported, but leave them zero in normal row-stage/detail profiles unless the explicit timer gate is enabled.
  - Add low-overhead emit-profile counters:
    - `trace_emit_group_probe_attempts`
    - `trace_emit_group_probe_successes`
    - `trace_emit_single_bitmask16_rows`
    - `trace_emit_single_bitmask8_rows`
    - `trace_emit_single_marker_rows`
    - `trace_emit_single_marker_runs`
    - `trace_emit_single_marker_pixels`
- Why testing:
  - V75 proved the nested timers are too intrusive for representative wall timing.
  - V75 suggested the largest bucket was unaccounted, but that could be timer/control overhead. V76 checks whether scalar marker fallback or grouping probes are actually present.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v76_slab_fill_counters:FASTEDGE_DIRECT_ROW_STAGE_PROFILE=1,FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v76-slab-fill-counters --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v76-slab-fill-counters/20260707T185347Z_e6f8e2257853_998b1b2ce5f3_8f0dc359f39a/`
- Result:
  - Preserved 1366 detections.
  - Profiled wall timing recovered near prior profile runs:
    - `detect_wall` p95: 1.996933 ms.
    - `emit_trace_cc_runs` p95: 1.067080 ms.
    - `trace_publish` p95: 0.737666 ms.
    - `trace_publish_row_emit` p95: 0.454880 ms.
    - `trace_slab_cell_fill` p95: 0.398119 ms.
    - `trace_slab_scan` p95: 0.044371 ms.
    - `decode_post` p95: 0.409537 ms.
  - Key p95 work counters:
    - `trace_emit_partial_cells`: 1952.200.
    - `trace_emit_dispatch_pair_same`: 469.050.
    - `trace_emit_dispatch_single_partial`: 957.950.
    - `trace_emit_single_bitmask16_rows`: 15091.200.
    - `trace_emit_single_bitmask8_rows`: 0.000.
    - `trace_emit_single_marker_rows`: 0.000.
    - `trace_emit_group_probe_attempts`: 0.000.
    - `trace_emit_raw_mixed_masks`: 12500.050.
    - `trace_emit_popcnt_le4_masks`: 3026.400.
    - `trace_emit_row_runs`: 9618.800.
- Decision:
  - Diagnostic complete and counters are useful to keep.
  - The scalar marker fallback is not the hot path on this dataset; it is zero at p95 and max in this run.
  - Group probe work is also zero; current grouping is almost entirely same-cutoff grouping and single 16-wide partial rows.
  - V77 should target the common 16-wide non-bitset fill path: reduce per-row bitmask16 read/emit overhead or reduce mixed-mask run expansion while preserving detections and row-run shape.

## V77 rejected - frame-buffer bitmask16 read path

- Status: rejected code speed probe; code removed after CM5 run.
- Code shape:
  - Start from V76.
  - Add env gate `FASTEDGE_DIRECT_FRAME_BITMASK16_READ=1`.
  - For the hot non-bitset single span-16 path in `emit_threshold_active_cell_slab_run_entries`, read the 16-byte threshold bitmask directly from the validated frame buffer using `row_base + x0`, avoiding construction of a row slice for that branch.
- Why testing:
  - V76 showed the scalar marker path is zero and the hot work is regular span-16 bitmask rows: `trace_emit_single_bitmask16_rows` p95 15091.200.
  - If row-slice setup/checking was a real part of the per-row overhead, direct frame reads should reduce `emit_trace_cc_runs` and wall p95 without changing detections.
- CM5 command:
  - `scripts/cm5-one-pass-detector-test.sh --case 'v76_default:' --case 'v77_frame_bitmask16:FASTEDGE_DIRECT_FRAME_BITMASK16_READ=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v77-frame-bitmask16 --allow-fail`
- Artifact:
  - `metrics/cm5-fastedge-runs-v77-frame-bitmask16/20260707T185729Z_e6f8e2257853_d008cbe65de3_4288531803f4/`
- Result:
  - Both cases preserved 1366 detections.
  - `v76_default`:
    - `detect_wall` p95: 1.955604 ms.
    - internal p95: 1.927668 ms.
    - `emit_trace_cc_runs` p95: 1.144050 ms.
    - `decode_post` p95: 0.358608 ms.
  - `v77_frame_bitmask16`:
    - `detect_wall` p95: 2.034103 ms.
    - internal p95: 2.002056 ms.
    - `emit_trace_cc_runs` p95: 0.995970 ms.
    - `decode_post` p95: 0.402038 ms.
- Decision:
  - Reject. The target `emit_trace_cc_runs` improved in this one-repeat run, but the actual goal metric regressed: wall p95 and internal p95 were both worse.
  - Do not promote and do not keep the env gate. The code was removed, leaving V76 counters and V75 gated timers as the current diagnostic baseline.

## V78 rejected - inline full-16 run push

- Status: rejected code speed probe; code removed after CM5 verification contradicted the opt-in result.
- Code shape:
  - Start from V76.
  - Add env gate `FASTEDGE_DIRECT_INLINE_FULL16_PUSH=1`.
  - In the hot non-bitset single span-16 path, handle `bits == u16::MAX` directly with `push_pending_component_run_entry` and a fixed 16-pixel count instead of routing through `push_bitmask16_component_run_entries`.
- Why testing:
  - V76 showed p95 work has many full masks (`trace_emit_raw_full_masks` p95 4149.750) and many single span-16 rows (`trace_emit_single_bitmask16_rows` p95 15091.200).
  - This should reduce helper overhead for the easiest full-mask case while leaving mixed-mask expansion unchanged.
- CM5 commands:
  - Probe: `scripts/cm5-one-pass-detector-test.sh --case 'v76_default:' --case 'v78_inline_full16:FASTEDGE_DIRECT_INLINE_FULL16_PUSH=1' --repeats 1 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v78-inline-full16 --allow-fail`
  - Opt-in verify: `scripts/cm5-one-pass-detector-test.sh --case 'v76_default:' --case 'v78_inline_full16:FASTEDGE_DIRECT_INLINE_FULL16_PUSH=1' --repeats 3 --threads 2 --no-baseline --no-build --no-upload --out metrics/cm5-fastedge-runs-v78-inline-full16-verify --allow-fail`
  - Baked default verify: `scripts/cm5-one-pass-detector-test.sh --case 'v78_default_baked:' --repeats 3 --threads 2 --no-baseline --out metrics/cm5-fastedge-runs-v78-default-baked --allow-fail`
- Artifacts:
  - `metrics/cm5-fastedge-runs-v78-inline-full16/20260707T190107Z_e6f8e2257853_70a7e503f538_0a0d16682c53/`
  - `metrics/cm5-fastedge-runs-v78-inline-full16-verify/20260707T190120Z_e6f8e2257853_70a7e503f538_0a0d16682c53/`
  - `metrics/cm5-fastedge-runs-v78-default-baked/20260707T190241Z_e6f8e2257853_f58a96265427_5cde22d3f3b9/`
- Result:
  - All V78 runs preserved 1366 detections.
  - One-repeat opt-in probe:
    - `v76_default` p95: 2.128610 ms.
    - `v78_inline_full16` p95: 1.876711 ms.
  - Three-repeat opt-in verification:
    - `v76_default` p95: 2.172571 / 1.865658 / 1.949391 ms.
    - `v78_inline_full16` p95: 1.847237 / 1.823298 / 2.119435 ms.
    - Opt-in average p95 improved from 1.995873 ms to 1.929990 ms, but one V78 repeat still had a worse p95 than two default repeats.
  - Baked-default verification after adding the env default:
    - `v78_default_baked` p95: 2.304061 / 2.275545 / 1.885581 ms.
    - This failed to reproduce the opt-in improvement and was worse than the V76 comparison set.
- Decision:
  - Reject. The opt-in A/B looked promising, but the baked default verification did not hold.
  - Remove `FASTEDGE_DIRECT_INLINE_FULL16_PUSH` from defaults and remove the env gate/code path.
  - Current code remains V76 diagnostics plus prior kept instrumentation, not V78.
