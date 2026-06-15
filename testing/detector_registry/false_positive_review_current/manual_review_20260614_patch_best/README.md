# Manual review 2026-06-14 patch best

Source sheet: testing/detector_registry/quality_missing_current/visual_review_20260614_patch_best/large_grid30_16_problem_frames.png

User review: all yellow and red detections in that sheet are real detections except the cap020 yellow entry.

- accepted_extra_detections.csv contains the 40 red suspects from the old scoring pass, now accepted as targets.
- rejected_targets.csv removes cap020 oracle_index/index 13 id 15 from the reviewed target set.

Review-v3 update:
- c3 ids 25/26, j4 ids 6/8, and m3 id 27 were not confirmed as real remaining misses and are removed from the active target set.
- Active current-best score for cm5_quality_verify_patch_20260614/large_grid30_16 is det=1365 matched=1365 missed=8 suspects=0 targets=1373.
- Real remaining misses: c7 ids 25/26, m2 id 27, m5 id 8, m6 id 27, m7 id 27, cap010 id 17, cap011 id 17.

Benchmark policy:
- Speed/quality comparisons should not count frame-boundary-clipped targets toward recovery counts unless explicitly doing an edge-tag experiment.
- Those excluded tags must be explicit reviewed targets, not a generic loss budget.
- Current best with --ignore-frame-clipped is det=1330 matched=1330 missed=8 suspects=0 targets=1338; 35 clipped targets/detections are ignored.
