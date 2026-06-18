# CM5 Fastedge ROI / Homography Rescue Work Summary

## 2026-06-17 SIMD / Split / Decode Speed Pass: No Stable Landed Win

Target device: CM5 only, 2 Rayon threads.

### Current state after this pass

No detector-speed code change from this pass was accepted. The attempted hot-loop simplification was removed after CM5 repeats showed no stable p95 improvement. The detector defaults are back on the prior 2-band `3/5` split.

Clean rebuilt CM5 proof after cleanup:

`metrics/cm5-fastedge-runs/20260617T000453Z_8743c520649c_b0cb2f35b412_7c70f76ca089`

Binary SHA256:

`7c70f76ca08938d891f9fe390a6d182558802cef081ed87f79b08d5ed76be881`

Detection-set result:

- `current_r01/r02/r03`: `1362` detections, exact.

Stage summary:

| case | detect p95 ms | emit p95 ms | roi p95 ms | hull p95 ms | boundary p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|---:|
| `current_r01` | 1.773 | 0.302 | 0.410 | 0.265 | 0.153 | 0.379 |
| `current_r02` | 1.911 | 0.302 | 0.407 | 0.255 | 0.158 | 0.346 |
| `current_r03` | 1.850 | 0.371 | 0.413 | 0.264 | 0.158 | 0.384 |

Local verification after cleanup:

- `cargo fmt --check`: pass.
- `cargo check -p eidos-detectors --features neon`: pass, existing warnings only.

### Rejected: unchecked relabel geometry append / row-ordered bounds update

Tried removing defensive work from the post-join relabel geometry loop:

- unchecked current-geometry append for `CcRun` rows,
- direct `x1 - x0` / `y + 1` arithmetic,
- row-ordered bounds update that skips later `y0.min()` and uses the current run row for `y1`.

Rebuilt CM5 run:

`metrics/cm5-fastedge-runs/20260616T235639Z_8743c520649c_17914742754d_5205b8582fe3`

Binary SHA256:

`5205b8582fe37add6408da5cd597bda6a4f98fd6eb7aee882efa0b2fa4711f8d`

Result: exact `1362`, but not faster in a stable way.

| case | detect p95 ms | max ms | result |
|---|---:|---:|---|
| `current_r01` | 1.900 | 2.436 | exact |
| `current_r02` | 1.799 | 2.342 | exact |
| `current_r03` | 1.747 | 2.342 | exact |
| `old_checked_r01` | 1.737 | 2.772 | exact |
| `old_checked_r02` | 1.815 | 6.090 | exact |
| `old_checked_r03` | 1.747 | 5.602 | exact |

The edit reduced some checked arithmetic but did not change the real data movement pattern, so it was removed rather than leaving another experimental branch in the hot path.

### Rejected: 1/2 direct split default

Single-run testing made `FASTEDGE_DIRECT_SPLIT_NUM=1 FASTEDGE_DIRECT_SPLIT_DEN=2` look promising, but repeats did not hold.

Rebuilt default-half run:

`metrics/cm5-fastedge-runs/20260617T000011Z_8743c520649c_69bb86063b68_bebe552a9c4d`

Binary SHA256:

`bebe552a9c4d601e246c8b966a50eb2d5a0248233af7b5d77ae56e08d5024454`

Result: exact `1362`, but p95 was `1.826-1.993 ms`, not better than the existing 3/5 split in repeated A/B.

Direct A/B on the same binary:

`metrics/cm5-fastedge-runs/20260617T000146Z_8743c520649c_69bb86063b68_bebe552a9c4d`

| case | p95 ms | result |
|---|---:|---|
| `split_half_r01` | 2.068 | exact |
| `split_half_r02` | 1.836 | exact |
| `split_half_r03` | 1.938 | exact |
| `split_35_r01` | 1.735 | exact |
| `split_35_r02` | 1.697 | exact |
| `split_35_r03` | 2.081 | exact |

Conclusion: 3/5 is still the better default.

### Rejected: 4-band and 8-band direct splitting

Run:

`metrics/cm5-fastedge-runs/20260617T000229Z_8743c520649c_2cf9da7d3bde_bebe552a9c4d`

4 bands stayed exact but did not beat 2-band p95 in repeated runs. 8 bands dropped to `655` detections and is invalid.

### Rejected: decode cap tweaks as default speedups

Runs:

- `metrics/cm5-fastedge-runs/20260617T000034Z_8743c520649c_69bb86063b68_bebe552a9c4d`
- `metrics/cm5-fastedge-runs/20260617T000113Z_8743c520649c_69bb86063b68_bebe552a9c4d`
- `metrics/cm5-fastedge-runs/20260617T000129Z_8743c520649c_69bb86063b68_bebe552a9c4d`

Findings:

- `FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=4`: faster in one run, but lost `c5,5`, `cap012,28`, and `g5-cap001,15`.
- `FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=6/7`: still lost detections.
- `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_VARIANTS=32/48/64`: lost detections.
- `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_VARIANTS=80`: exact, but the speed win did not repeat.

Conclusion: decode caps remain diagnostic only. They are not accepted defaults unless the missing detections are recovered elsewhere.

### Deep profile takeaway

Profile run:

`metrics/cm5-fastedge-runs/20260616T235710Z_8743c520649c_17914742754d_5205b8582fe3`

Binary SHA256:

`5205b8582fe37add6408da5cd597bda6a4f98fd6eb7aee882efa0b2fa4711f8d`

On hard 1280-wide frames, the direct path is still dominated by:

- parallel band emit/label/join: hundreds of microseconds,
- serial post-join relabel/geometry rebuild: hundreds of microseconds,
- ROI quad/hull/boundary/decode work after that.

This supports the previous PMU conclusion: the biggest remaining target is not branch prediction and not a simple NEON threshold loop. It is data movement over row-run and root arrays. `CcRun` is currently four `usize`s, so each row run is 32 bytes on CM5. Hard frames walk roughly 10k-15k row runs multiple times. The next serious speed path is either:

- compact `CcRun` storage using 16-bit coordinates and 32-bit labels, or
- eliminating/reducing the second full row-run walk by carrying final-root geometry forward from labeling.

## 2026-06-16 SIMD / Work-Reduction Pass: Parallel Relabel Rejected

Target device: CM5 only, 2 Rayon threads.

### Current proof after cleanup

Fresh rebuilt CM5 run after removing the rejected split-relabel experiment:

`metrics/cm5-fastedge-runs/20260616T234950Z_8743c520649c_69bd31cce317_cacc5f141b95`

Binary SHA256:

`cacc5f141b95cee7c27cad1913b11dc91c8a1679e0d06276e54ebb5a5f99cc48`

Detection-set result:

- `current_r01/r02/r03`: `1362` detections, exact.

Stage summary:

| case | detect p95 ms | emit p95 ms | roi p95 ms | hull p95 ms | boundary p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|---:|
| `current_r01` | 1.767 | 0.321 | 0.418 | 0.264 | 0.140 | 0.344 |
| `current_r02` | 1.721 | 0.326 | 0.400 | 0.261 | 0.152 | 0.365 |
| `current_r03` | 1.912 | 0.396 | 0.391 | 0.255 | 0.141 | 0.364 |

### Deep profile conclusion

CM5 PMU and internal profiles agree: this path is not primarily branch-miss limited. Backend stalls dominate, and the hard frames still generate thousands of CC row-runs and effectively full-frame ROI coverage.

Representative profiled run:

`metrics/cm5-fastedge-runs/20260616T234424Z_8743c520649c_eca2d79dc33c_67b4f54fa7e5`

Binary SHA256:

`67b4f54fa7e5b120c1d95314a29f75fdf8085b77b136d0c312c492b99634c011`

It stayed exact at `1362`. The direct profiles show the expensive hard-frame pattern:

- Band emit/label commonly consumes hundreds of microseconds.
- Post-join relabel/geometry also consumes hundreds of microseconds on hard frames.
- The costly operation is mostly serial data movement over row-runs and parent/root arrays. The parent lookup is irregular enough that a simple NEON rewrite is not the main lever.

### Rejected: env-gated parallel relabel+geometry

Attempted `FASTEDGE_DIRECT_PAR_RELABEL_GEOM=1` to split post-join relabel/geometry between the two image bands.

First rebuilt run exposed a correctness bug:

`metrics/cm5-fastedge-runs/20260616T234053Z_8743c520649c_0602feaa8261_586531dc8aa3`

Binary SHA256:

`586531dc8aa34f3196fb61ef83158f5d7a7ddbdda3d228e18e9efd3afb04c1d3`

The parallel path panicked on stale bottom-only root hull state and dropped almost the whole detection set. That bug was fixed by preserving the serial path's first-touch geometry reset semantics.

Correctness-fixed run:

`metrics/cm5-fastedge-runs/20260616T234238Z_8743c520649c_eca2d79dc33c_67b4f54fa7e5`

Binary SHA256:

`67b4f54fa7e5b120c1d95314a29f75fdf8085b77b136d0c312c492b99634c011`

Result: exact `1362`, but timing was mixed and max worsened.

Storage-reuse version:

`metrics/cm5-fastedge-runs/20260616T234734Z_8743c520649c_f0ed38efae6b_bb44873405e9`

Binary SHA256:

`bb44873405e9afff83c815a5b54712afeda704dca92c4c081c15c685ea7350a9`

Result: exact `1362`, but p95 was still worse/mixed and max remained worse than current. The experiment was removed, not promoted.

### Rejected: relabel chains / candidate-root deferral as-is

Run:

`metrics/cm5-fastedge-runs/20260616T234527Z_8743c520649c_eca2d79dc33c_67b4f54fa7e5`

Binary SHA256:

`67b4f54fa7e5b120c1d95314a29f75fdf8085b77b136d0c312c492b99634c011`

Cases:

- `chains`: `FASTEDGE_DIRECT_RELABEL_GEOM=0 FASTEDGE_DIRECT_RELABEL_CHAINS=1 TRACE_USE_PREBUILT_CURRENT_GEOM=0 TRACE_USE_PREBUILT_CURRENT_EXTREMA=0 TRACE_USE_PREBUILT_CURRENT_CHAINS=1`
- `chains_scan`: same plus `TRACE_COMPACT_SCAN_CC_RUNS=0`

Both were exact at `1362`, but slower than current. The chain path moved work into ROI/hull/boundary and did not reduce total p95.

### Rejected: supplemental decode caps as a speed path

Run:

`metrics/cm5-fastedge-runs/20260616T234344Z_8743c520649c_eca2d79dc33c_67b4f54fa7e5`

Binary SHA256:

`67b4f54fa7e5b120c1d95314a29f75fdf8085b77b136d0c312c492b99634c011`

Results:

- `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_ATTEMPTS_PER_SOURCE=4`: lost 3 detections.
- `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_OUTPUT_PER_SOURCE=4`: lost 3 detections.
- `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_VARIANTS=48`: lost 1 detection.

Decode-side caps are not safe unless we replace the lost detections elsewhere. Also note: multi-env `--case` values must be space-separated; comma-separated values become a single env assignment and are not reliable proof.

### Next code-level paths

- Reduce or replace the second row-run walk. The direct emitter already labels row-runs, then post-join relabel/geometry walks the run list again. A valid win needs to merge final-root geometry without the full second pass or make that pass touch only roots that can contribute to quads.
- Improve candidate-root selection before geometry/hull, not after. Current ROI coverage is still effectively full-frame in hard cases, so later filters spend time proving obvious non-tags.
- Investigate a label-root geometry merge that builds per-label extrema/spans during row labeling and merges by final root over labels/spans, not every run. This may be more SIMD/cache friendly because it shifts work from irregular parent lookup per run to denser label arrays.
- Keep decode caps only as diagnostic probes until the exact lost detections are recovered by a faster source.

## 2026-06-16 Deep CM5 Timing Pass: Fast Bounds Relabel Default

Target device: CM5 only, 2 Rayon threads.

### Accepted code changes

- Added `FASTEDGE_DIRECT_LABEL_PROFILE=1`, an env-gated direct-label profiler that reports row-run counts, same-row reuse, overlap scans, union calls, find calls, and new labels. It is disabled by default and does not run on the normal detector path.
- Promoted `FASTEDGE_DIRECT_RELABEL_FAST_BOUNDS=1` in live fastedge defaults.

### Why fast-bounds relabel was promoted

The deep profile showed direct CC run emission is still dominated by row mask/run emission and repeated run-data movement, not branch misses or union-find:

- Direct lean profile over the suite: about 58% emit, 20% label, 8% active-cell select.
- Label profile: about 269k row-runs, 256k overlap scans, 7.9k union calls. Union calls are only about 2.9% of row-runs, so union-find is not the primary wall.
- PMU clean run: IPC about 2.39, branch miss about 0.17%, backend stalls about 18% of cycles, frontend stalls about 1.2% of cycles. This points at data movement / backend pressure more than branch prediction.

`FASTEDGE_DIRECT_RELABEL_FAST_BOUNDS=1` removes avoidable bounds prefill work during the post-label bounds rebuild. It preserved the exact detection set in repeated CM5 runs and produced a small but source-equivalent p95 improvement.

### Fresh promoted-default CM5 run

Artifact:

`metrics/cm5-fastedge-runs/20260616T202009Z_8743c520649c_b58a3c05977b_b1d2ff0be903`

Binary SHA256:

`b1d2ff0be9034bb3cb8237e449d092e569682ea365625b72b9b5b923b2fbfa5c`

Source tree SHA256:

`b58a3c05977b5e87be6c2ec6b12facd5a473f5cd05172c5e41cc71502d00172e`

Detection-set result:

- `current_fast_bounds_default_r01` through `r05`: `1362` detections every run.

Mean over 5 repeats:

| metric | ms |
|---|---:|
| avg | 1.205 |
| p50 | 1.266 |
| p90 | 1.684 |
| p95 | 1.889 |
| p99 | 2.488 |
| max | 3.228 |

Top stage p95 means:

| stage | p95 ms |
|---|---:|
| `emit_trace_cc_runs` | 0.757 |
| `roi_quads` | 0.567 |
| `decode_post` | 0.395 |
| `append_boundary_extrema_quads` | 0.311 |
| `mask_prep` | 0.301 |
| `append_hull_dp_quads` | 0.289 |

### Rejected or not promoted in this pass

- `FASTEDGE_DIRECT_LEAN_BOUNDS=1`: invalid, lost 153 detections.
- `FASTEDGE_DIRECT_LEAN_BOUNDS=1 FASTEDGE_DIRECT_LEAN_BOUNDS_ROOTS=1`: invalid, lost 105 detections.
- `FASTEDGE_DIRECT_LEAN_PREGROUP=1`: source-equivalent but not consistently faster.
- `FASTEDGE_DIRECT_LEAN_OCT_PENDING=1`: source-equivalent but not consistently faster.
- `FASTEDGE_DIRECT_LEAN_QUAD_PENDING=0`: source-equivalent but not consistently faster.
- `FASTEDGE_DIRECT_LEAN_GAP2=1`: invalid, lost 1 detection.
- `FASTEDGE_LIVE_DISABLE_SUPPLEMENTAL_VARIANTS=1`: invalid, lost 3 detections.
- `FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=4`: invalid, lost 2 detections.
- `FASTEDGE_SKIP_QUAD_DEDUP=1`: invalid, produced 1 extra detection.
- `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_ATTEMPTS_PER_SOURCE=8`: exact in repeated tests and trimmed decode a bit, but mean p95 was roughly tied with current (`1.873ms` vs `1.900ms` in one 5-repeat run), so it was left as a candidate rather than promoted.

### Next best paths

- Attack `emit_trace_cc_runs` directly. The evidence points at active-cell row emission and run-list traffic, not union-find. The likely useful work is either a more compact current-run representation or a fused current-run-to-boundary/hull path that avoids rereading the same large `CcRun` list.
- Replace the compact-boundary source with a quality-equivalent current-run boundary source. Prior `current_geom` was much cheaper in boundary work but lost/swam detections; fixing that parity loss is still the biggest structural route to sub-1ms.
- Reduce decode variant construction without losing the 3 supplemental-carried detections. Supplemental caps are close but not strong enough to promote yet.

## 2026-06-16 Current Geometry Supplement + Span Cleanup

Target device: CM5 only, 2 Rayon threads.

### Rejected for promotion: exact current subcomponent boundary repair

Fresh CM5 build after replacing the current subcomponent previous-row merge with a sorted overlap window:

`metrics/cm5-fastedge-runs/20260616T175806Z_8743c520649c_79f89253fdea_dfc0a27bbec2`

Binary SHA256:

`dfc0a27bbec2dbb6db41c9ecc41efd06e026e892bfcec450cb813307d67a1f7b`

Cases:

- `base`: current default compact-boundary path.
- `current_geom`: `FASTEDGE_DIRECT_RELABEL_GEOM=1 FASTEDGE_APPEND_CURRENT_COMPONENT_BOUNDARY_EXTREMA_QUADS=1`.
- `current_sub_bbox`: `current_geom` plus `FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENTS=1 FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENT_BBOX_ALL_RUNS=1`.

Detection-set result:

| case | detections | missing vs base | extra vs base |
|---|---:|---|---|
| `base_r01/r02/r03` | 1362 | none | none |
| `current_geom_r01/r02/r03` | 1361 | `c9,10`; `g5-cap005,5` | `c7,1`; `cap021,25` |
| `current_sub_bbox_r01/r02/r03` | 1362 | none | none |

Stage result:

| case | detect p95 ms | emit p95 ms | materialize p95 ms | roi p95 ms | boundary p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|---:|
| `base_r01` | 2.207 | 0.749 | 0.078 | 0.655 | 0.250 | 0.466 |
| `base_r02` | 2.358 | 0.886 | 0.079 | 0.667 | 0.255 | 0.465 |
| `base_r03` | 2.281 | 0.733 | 0.084 | 0.662 | 0.255 | 0.479 |
| `current_geom_r01` | 2.285 | 1.143 | 0.002 | 0.537 | 0.132 | 0.445 |
| `current_geom_r02` | 2.129 | 1.006 | 0.001 | 0.459 | 0.133 | 0.442 |
| `current_geom_r03` | 2.077 | 0.936 | 0.001 | 0.528 | 0.131 | 0.452 |
| `current_sub_bbox_r01` | 2.808 | 0.946 | 0.002 | 1.219 | 0.919 | 0.453 |
| `current_sub_bbox_r02` | 2.711 | 0.888 | 0.002 | 1.212 | 0.908 | 0.460 |
| `current_sub_bbox_r03` | 2.637 | 0.941 | 0.001 | 1.221 | 0.916 | 0.475 |

Conclusion: not promotable. The subcomponent bbox path proves that current-run data can recover exact detection parity without compact materialization, but the current implementation is too expensive. The sorted overlap-window repair improved the previous-row union work, but the path still pays about `0.91ms p95` in boundary and about `1.21ms p95` in ROI/candidate work. The viable direction remains fixing the fast `current_geom` parity loss directly, not promoting subcomponent recomputation.

### Rejected: current-boundary bbox-all-runs supplement

Fresh CM5 build:

`metrics/cm5-fastedge-runs/20260616T174055Z_8743c520649c_f5f672b0659e_d0ffd3f8240f`

Binary SHA256:

`d0ffd3f8240f9ea48c7bad9c67f82ed151286dfc05fdeb2dec4e86d24711754a`

Cases:

- `base`: current default.
- `current_geom`: `FASTEDGE_DIRECT_RELABEL_GEOM=1 FASTEDGE_APPEND_CURRENT_COMPONENT_BOUNDARY_EXTREMA_QUADS=1`.
- `current_geom_suppbbox`: same as `current_geom` plus `FASTEDGE_CURRENT_BOUNDARY_SUPPLEMENT_BBOX_ALL_RUNS=1`.

Detection-set result:

| case | detections | missing vs base | extra vs base |
|---|---:|---|---|
| `current_geom_r01/r02/r03` | 1361 | `c9,10`; `g5-cap005,5` | `c7,1`; `cap021,25` |
| `current_geom_suppbbox_r01/r02/r03` | 1361 | `cap010,28`; `j1,25` | `cap021,25` |

Stage result:

| case | detect p95 ms | emit p95 ms | materialize p95 ms | roi p95 ms | boundary p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|---:|
| `base_r01` | 2.266 | 0.679 | 0.078 | 0.706 | 0.258 | 0.473 |
| `base_r02` | 2.639 | 0.695 | 0.078 | 0.739 | 0.253 | 0.470 |
| `base_r03` | 2.267 | 0.751 | 0.079 | 0.653 | 0.252 | 0.449 |
| `current_geom_r01` | 2.388 | 0.868 | 0.002 | 0.581 | 0.131 | 0.436 |
| `current_geom_r02` | 2.117 | 0.920 | 0.001 | 0.595 | 0.131 | 0.428 |
| `current_geom_r03` | 2.236 | 1.035 | 0.001 | 0.493 | 0.130 | 0.421 |
| `current_geom_suppbbox_r01` | 2.372 | 0.869 | 0.001 | 0.581 | 0.248 | 0.485 |
| `current_geom_suppbbox_r02` | 2.071 | 0.925 | 0.002 | 0.594 | 0.250 | 0.478 |
| `current_geom_suppbbox_r03` | 2.654 | 1.054 | 0.001 | 0.724 | 0.249 | 0.486 |

Conclusion: rejected. The supplement changes which detections fail instead of restoring exact parity, and it pushes boundary cost back near compact-boundary cost. This is not a valid route to eliminating compact materialization.

### Accepted: use stored active-cell spans in direct emitter loops

Code change:

- Existing `DirectActiveCell` already carries `x0`/`x1`.
- Updated the remaining specialized direct-emitter row loops to use those spans instead of recomputing `cell.index * 16` and `min(x0 + 16, width)` inside each image row.
- No threshold, ROI, decode, or quality behavior changed intentionally.

Fresh CM5 build:

`metrics/cm5-fastedge-runs/20260616T174359Z_8743c520649c_bc7d2f5793ab_6b120aea6d83`

Binary SHA256:

`6b120aea6d8324a0a0d71354d55520ce164684eece9ba42e3c32b8a874f7e14c`

Detection-set comparison:

- `base_r01/r02/r03`: `1362` detections, `0` missing, `0` extra.

Stage result:

| case | detect p95 ms | emit p95 ms | materialize p95 ms | roi p95 ms | boundary p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|---:|
| `base_r01` | 2.226 | 0.800 | 0.078 | 0.631 | 0.254 | 0.457 |
| `base_r02` | 2.163 | 0.808 | 0.079 | 0.702 | 0.254 | 0.462 |
| `base_r03` | 2.314 | 0.668 | 0.078 | 0.695 | 0.251 | 0.463 |

Conclusion: accepted as a correctness-neutral cleanup, but not a decisive p95-class speedup. It reduces redundant address math in the hot direct-emitter row loops; remaining `emit_trace_cc_runs` cost is still dominated by active-cell selection, mixed-cell bitmask-to-run emission, and row labeling.

### Accepted: precompute hamming-0 centers for supplemental variant filtering

Code change:

- `filter_variant_quads_not_near_detections` now precomputes hamming-0 detection centers once per call.
- It compares fixed-point center distances from `quad_center_x4` instead of recomputing float centers for every candidate quad against every prior detection.
- No candidate policy, distance threshold, decode rule, or quality rule changed intentionally.

Fresh CM5 build:

`metrics/cm5-fastedge-runs/20260616T174817Z_8743c520649c_d2eb6c610e9e_8f389400d2eb`

Binary SHA256:

`8f389400d2eb0c4f8ea2cccfa27477f812bd908cc4d2fbb5bc7a35952d130ec5`

Detection-set comparison:

- `base_r01/r02/r03`: `1362` detections, `0` missing, `0` extra.

Decode-side stage result:

| case | detect p95 ms | decode_post p95 ms | build_primary p95 ms | decode_base p95 ms | prepare_supp_source p95 ms | pregate_supp_source p95 ms | build_supp p95 ms | decode_supp p95 ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `base_r01` | 2.458 | 0.432 | 0.121 | 0.088 | 0.0147 | 0.0072 | 0.100 | 0.064 |
| `base_r02` | 1.966 | 0.449 | 0.122 | 0.097 | 0.0158 | 0.0071 | 0.099 | 0.065 |
| `base_r03` | 2.119 | 0.435 | 0.120 | 0.087 | 0.0147 | 0.0080 | 0.100 | 0.065 |

Conclusion: accepted as a small exact decode-side cleanup. It trims repeated center math in supplemental filtering, but `decode_post` is still dominated by building and decoding the primary/supplemental variant sets.

### Accepted: realtime double-buffered luma Arc path

Code change:

- `styx_aruco16h5_realtime` now keeps two `Arc<[u8]>` luma buffers and alternates between them.
- Each frame writes luma into the inactive Arc backing with `Arc::make_mut`, then passes that Arc directly to `detect_luma_arc`.
- This removes the previous per-frame `raw_luma.clone().into_boxed_slice()` before detector entry.

Verification:

- `cargo check -p eidos-benches --bin styx_aruco16h5_realtime --features styx-realtime` passes.

Conclusion: accepted for the live runner. This is not a still-image detector-core CM5 timing win, but it fixes the live app path so the detector can receive caller-provided luma backing without an extra clone.

## 2026-06-16 Direct Compact Materialization Pass

Target device: CM5 only, 2 Rayon threads.

### Accepted code change

- Added `CompactRunImage::rebuild_from_sorted_row_runs`.
- Switched `materialize_cc_runs_compact_runs` to use it when `FASTEDGE_MATERIALIZE_CC_RUNS_DIRECT=1`.
- Promoted `FASTEDGE_MATERIALIZE_CC_RUNS_DIRECT=1` in live fastedge defaults.
- This removes the temporary `Vec<BinaryRun>` copy and builds compact row runs directly from current `CcRun` rows.

### Verification artifact

Fresh CM5 build:

`metrics/cm5-fastedge-runs/20260616T173332Z_8743c520649c_8adb9ee4ed26_af5022f28b62`

Binary SHA256:

`af5022f28b6288d7e95384db0f7b1281f821d300c3d0bfb524d93c7bdb6184b3`

Detection-set comparison:

- New default `base_r01/r02/r03`: `1362` detections, `0` missing, `0` extra.
- `old_materialize_r01/r02/r03` with `FASTEDGE_MATERIALIZE_CC_RUNS_DIRECT=0`: also exact.

Materialization stage result:

| case | materialize avg ms | materialize p50 ms | materialize p95 ms | materialize max ms |
|---|---:|---:|---:|---:|
| `base_r01` | 0.044 | 0.046 | 0.079 | 0.111 |
| `base_r02` | 0.044 | 0.046 | 0.078 | 0.110 |
| `base_r03` | 0.044 | 0.046 | 0.079 | 0.110 |
| `old_materialize_r01` | 0.048 | 0.049 | 0.097 | 0.134 |
| `old_materialize_r02` | 0.049 | 0.049 | 0.094 | 0.153 |
| `old_materialize_r03` | 0.050 | 0.048 | 0.095 | 0.168 |

Conclusion: accepted. This is not the full compact-materialization elimination requested in the goal, but it removes the extra temporary vector pass and saves about `0.016-0.019ms p95` in the remaining materialization stage without changing detections.

Whole detector p95 in this artifact was noisy because `roi_quads` had unrelated tails, so the stage-local materialization timing is the valid evidence for this change.

### Rejected fair-shot experiments from this pass

ROI gap-1 LUT expansion:

Artifact:

`metrics/cm5-fastedge-runs/20260616T172535Z_8743c520649c_6f8e57bed0b8_62c3db0f25b0`

- `FASTEDGE_DIRECT_TRACE_ROI_GAP1_LUT=1`
- Exact: `1362`, `0` missing, `0` extra.
- Not faster: ROI p95 was about `0.696-0.716ms` versus same-run base about `0.627-0.686ms`.
- Rejected and removed from the code path.

ROI interval premerge:

Artifact:

`metrics/cm5-fastedge-runs/20260616T172740Z_8743c520649c_a57eb0879090_ca973660b47d`

- `FASTEDGE_DIRECT_TRACE_ROI_PREMERGE_INTERVALS=1`
- Exact: `1362`, `0` missing, `0` extra.
- Not faster: detect p95 rose to about `2.28-2.39ms`; premerge+LUT was also not better.
- Rejected and removed from the code path.

Supplemental variant skip/cap sweep:

Artifact:

`metrics/cm5-fastedge-runs/20260616T172829Z_8743c520649c_a57eb0879090_ca973660b47d`

- `FASTEDGE_LIVE_SUPPLEMENTAL_SKIP_CENTER_PX=48/56/64`: all exact at `1362`, but timing was noisy and did not prove a reliable win.
- `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_OUTPUT_PER_SOURCE=1/2`: reduced decode/build cost, but lost 3 detections (`1359`), so rejected.
- Lesson: the supplemental path has about `0.07-0.11ms` of removable work, but blunt source caps remove necessary candidates. The next useful version needs source-aware pruning, not a global cap.

## 2026-06-16 Current-Run Geometry / Boundary Speed Pass

Current worktree:

`/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/Github/Eidos`

Target device: CM5 only, 2 Rayon threads.

### Code changes

- Optimized `run_boundary_extrema_quad` and `current_cc_runs_boundary_extrema_quad`.
- Previous implementation visited every foreground run overlapping each component bbox row.
- New implementation uses only the first and last overlapping run per row. Interior runs cannot change the extrema for `x + y` or `x - y`, so this is intended to be geometry-equivalent.
- Added gated current-run row-sweep experiment:
  - `FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENT_BBOX_ALL_RUNS_ROW_SWEEP=1`
  - It computes compact-style subcomponent bboxes, then scans row runs against active bboxes.

### CM5 artifact

Fresh build:

`metrics/cm5-fastedge-runs/20260616T171218Z_8743c520649c_028082e97547_4d4fb39fc083`

Binary SHA256:

`4d4fb39fc08374f0d8601617dcaa350f3bb3c38ab234914b409610a67414bc19`

Detection-set comparison against `base_r01`:

All cases in this run had `0` missing and `0` extra detections:

- `base_r01/r02/r03`
- `subcomp_bboxruns_r01/r02/r03`
- `subcomp_rowsweep_r01/r02/r03`

### Result: endpoint-only compact boundary is a real base win

Base after endpoint-only boundary optimization:

| case | detections | detect p95 ms | ROI p95 ms | boundary p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|
| `base_r01` | 1362 | 2.173 | 0.680 | 0.250 | 0.472 |
| `base_r02` | 1362 | 2.054 | 0.619 | 0.254 | 0.501 |
| `base_r03` | 1362 | 2.216 | 0.705 | 0.256 | 0.449 |

Previous base boundary was roughly `0.315ms p95`, so the endpoint-only rewrite saves about `0.06ms p95` in boundary without changing the detection set.

### Result: exact current-boundary replacement is still too slow

`FASTEDGE_DIRECT_RELABEL_GEOM=1 FASTEDGE_APPEND_CURRENT_COMPONENT_BOUNDARY_EXTREMA_QUADS=1 FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENTS=1 FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENT_BBOX_ALL_RUNS=1`

| case | detections | detect p95 ms | ROI p95 ms | boundary p95 ms |
|---|---:|---:|---:|---:|
| `subcomp_bboxruns_r01` | 1362 | 3.088 | 1.378 | 0.981 |
| `subcomp_bboxruns_r02` | 1362 | 2.933 | 1.361 | 1.039 |
| `subcomp_bboxruns_r03` | 1362 | 2.777 | 1.404 | 0.927 |

This remains exact but too expensive. It should not be promoted.

### Result: row-sweep version is exact but not faster enough

`FASTEDGE_DIRECT_RELABEL_GEOM=1 FASTEDGE_APPEND_CURRENT_COMPONENT_BOUNDARY_EXTREMA_QUADS=1 FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENTS=1 FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENT_BBOX_ALL_RUNS_ROW_SWEEP=1`

| case | detections | detect p95 ms | ROI p95 ms | boundary p95 ms |
|---|---:|---:|---:|---:|
| `subcomp_rowsweep_r01` | 1362 | 2.680 | 1.451 | 1.051 |
| `subcomp_rowsweep_r02` | 1362 | 2.693 | 1.450 | 1.028 |
| `subcomp_rowsweep_r03` | 1362 | 2.809 | 1.480 | 1.139 |

Conclusion: the exact compact-equivalent current-boundary model is still dominated by subcomponent/bbox work. The row-sweep form did not reduce enough work.

### Important rejected path: count-equal is not exact

Artifact:

`metrics/cm5-fastedge-runs/20260616T171324Z_8743c520649c_028082e97547_4d4fb39fc083`

`FASTEDGE_DIRECT_RELABEL_GEOM=1 FASTEDGE_APPEND_CURRENT_COMPONENT_BOUNDARY_EXTREMA_QUADS=1 FASTEDGE_CURRENT_BOUNDARY_PER_ROI_SPANS=1`

This looked attractive:

- materialize compact runs p95: about `0.001-0.002ms`
- ROI p95: about `0.471-0.514ms`
- boundary p95: about `0.129-0.131ms`

But detection-set diff showed:

- missing: `c9,10; g5-cap001,15; g5-cap005,5`
- extra: `c7,1; cap021,25; g5-cap002,19`

It matched the total count (`1362`) but not the exact detections. Reject as a detector candidate.

### ROI-scoped direct-run emission experiment

Artifact:

`metrics/cm5-fastedge-runs/20260616T171428Z_8743c520649c_028082e97547_4d4fb39fc083`

All tested scoped-emission cases were exact: `0` missing, `0` extra versus `base_r01`.

Best-looking case:

`FASTEDGE_DIRECT_TRACE_ROIS=1 FASTEDGE_DIRECT_TRACE_ROI_PAD=16 FASTEDGE_DIRECT_TRACE_ROI_MAX_AREA_X1000=950`

| case | detections | detect p95 ms | emit p95 ms | ROI p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|
| `trace_rois_pad16_r01` | 1362 | 2.130 | 0.753 | 0.673 | 0.461 |
| `trace_rois_pad16_r02` | 1362 | 2.153 | 0.700 | 0.679 | 0.478 |
| `trace_rois_pad16_r03` | 1362 | 2.192 | 0.734 | 0.626 | 0.483 |

Same-run base:

| case | detections | detect p95 ms | emit p95 ms | ROI p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|
| `base_r01` | 1362 | 2.540 | 1.095 | 0.683 | 0.500 |
| `base_r02` | 1362 | 2.873 | 0.753 | 0.761 | 0.506 |
| `base_r03` | 1362 | 2.276 | 0.637 | 0.689 | 0.490 |

Conclusion: ROI-scoped direct-run emission is exact and promising, especially for emit-tail reduction, but needs more repeat validation before defaulting.

### Current status against goal items

- Fuse current-run geometry during direct relabel:
  - Partially advanced. Endpoint-only boundary optimization landed as an exact base win.
  - Direct current-boundary replacement remains unresolved: cheap paths lose/exchange detections; exact subcomponent bbox paths are too slow.
- Eliminate compact-run materialization:
  - Partially improved.
  - Direct compact rebuild from current `CcRun` rows reduced the remaining materialization stage from about `0.094-0.097ms p95` to about `0.078-0.079ms p95`.
  - `current_root_spans` proves materialization can drop to ~`0.001ms p95`, but it is not exact.
- Fix zero-copy source frame:
  - Current CM5 source setup is already about `0.003-0.005ms p95`; the old `0.29-0.35ms p95` issue is not present in the current measured path.
- NEON mixed-cell pixel count:
  - Existing mixed-cell emission already uses NEON compare-to-bitmask helpers on AArch64.
  - Remaining speed issue is branch/control flow and amount of emitted work, not absence of NEON.
- Avoid building variants that cannot decode:
  - Not solved yet.
  - Current decode-post p95 remains about `0.45-0.50ms` in exact base runs.

### Next best paths

1. Validate `FASTEDGE_DIRECT_TRACE_ROIS=1 FASTEDGE_DIRECT_TRACE_ROI_PAD=16` over more repeats and consider making it default if exact/timing holds.
2. Build a faster exact compact-equivalent current-boundary path by avoiding subcomponent bbox-all-runs scanning entirely. The current row-sweep still does too much active-bbox/run intersection work.
3. Look at decode-post next: base decode, primary variant build, supplemental variant build, and supplemental decode together cost about `0.30-0.50ms p95`.

## Worktree

All detector code edits and CM5 timing experiments for this work were done in my isolated worktree:

`/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/Github/Eidos-codex-roi-quads-20260616T103421Z`

The main checkout was not used for detector code edits or timing runs. The main checkout was only updated with this summary file.

All CM5 timing runs used:

`scripts/cm5-fastedge-run.sh`

Before each CM5 timing run I checked both local and remote process state for other agents' builds or detector runs. When another agent had an active CM5 run, I waited and did not start a conflicting test.

The CM5 dataset used was the full local 78-image corpus:

`/var/lib/helios/eidos-opencv-neon/eidos/stills/local78_20260605`

The archived run metadata reported `manifest_rows=79`, which is 78 images plus the CSV header.

## Main Code Area

All experimental detector changes were in:

`crates/detectors/src/aruco/fastedge.rs`

The major env-gated additions were:

- `FASTEDGE_LIVE_ID_GRID_RESCUE`
- `FASTEDGE_LIVE_ID_GRID_RESCUE_AFTER_PRIMARY`
- `FASTEDGE_LIVE_ID_GRID_RESCUE_MIN_SEEDS`
- `FASTEDGE_LIVE_ID_GRID_RESCUE_MAX_QUADS`
- `FASTEDGE_LIVE_ID_GRID_RESCUE_MAX_RMSE`
- `FASTEDGE_LIVE_ID_GRID_RESCUE_MAX_NEAREST_SPACING_X100`
- `FASTEDGE_LIVE_ID_GRID_RESCUE_FULLY_IN_FRAME`
- `FASTEDGE_LIVE_ID_GRID_RESCUE_MODEL=affine|homography|both`
- `FASTEDGE_LIVE_ID_GRID_RESCUE_SCALES_X100`
- `FASTEDGE_LIVE_ID_GRID_RESCUE_HOMOGRAPHY_PROJECT_QUADS`
- `FASTEDGE_LIVE_BOUNDARY_EXTREMA_MAX_HULL_QUADS`

The new rescue path uses already decoded IDs as grid seeds, fits an affine or homography model over marker ID grid coordinates, predicts missing marker locations, and decodes a small set of generated quads instead of doing broad ROI work.

## Key Run Artifacts

Important CM5 archives from this worktree:

- `metrics/cm5-fastedge-runs/20260616T130625Z_83ebe5ad58c8_31cdfb17b57f_fd8038adaa2e`
- `metrics/cm5-fastedge-runs/20260616T131356Z_83ebe5ad58c8_8ee09f74a63d_89e8b8d6de52`
- `metrics/cm5-fastedge-runs/20260616T131511Z_83ebe5ad58c8_8ee09f74a63d_89e8b8d6de52`
- `metrics/cm5-fastedge-runs/20260616T132405Z_83ebe5ad58c8_12a072d7d1fa_3e6af22fe32e`
- `metrics/cm5-fastedge-runs/20260616T133242Z_83ebe5ad58c8_2f35617dd0df_438e36e7d2ef`
- `metrics/cm5-fastedge-runs/20260616T133526Z_83ebe5ad58c8_2f35617dd0df_438e36e7d2ef`
- `metrics/cm5-fastedge-runs/20260616T133757Z_83ebe5ad58c8_2f35617dd0df_438e36e7d2ef`
- `metrics/cm5-fastedge-runs/20260616T133916Z_83ebe5ad58c8_2f35617dd0df_438e36e7d2ef`
- `metrics/cm5-fastedge-runs/20260616T134612Z_83ebe5ad58c8_62042b815798_e00ad02d74dd`
- `metrics/cm5-fastedge-runs/20260616T134909Z_83ebe5ad58c8_62042b815798_e00ad02d74dd`
- `metrics/cm5-fastedge-runs/20260616T135218Z_83ebe5ad58c8_62042b815798_e00ad02d74dd`

Visual verification sheets created:

- `docs/roi_visual_verification_idgrid/sheet.png`
- `docs/roi_visual_verification_homography/sheet.png`
- `docs/roi_visual_verification_no_boundary/sheet.png`
- `docs/roi_visual_verification_translated_no_boundary/sheet.png`
- `docs/roi_visual_verification_adaptive_boundary_cap27/sheet.png`
- `docs/roi_visual_verification_full_compact/sheet.png`

## Baseline Timing Breakdown

Representative current baseline from `20260616T132405Z_...`:

| case | detections | detect p95 ms | roi p95 ms | trace p95 ms | hull p95 ms | boundary p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `current` | 1348 | 3.953 | 1.525 | 1.246 | 0.431 | 0.434 | 0.612 |

The ROI p95 was not a single isolated function. It included ROI selection, trace CC run emission/materialization, compact trace, hull-DP, boundary-extrema, dedup, and variant-source preparation. In practice, the expensive pieces were:

- compact trace on some frames,
- hull-DP and boundary-extrema geometry,
- repeated candidate expansion/decode work downstream.

The main high-impact observation was that boundary-extrema is expensive but still needed for a small set of real detections. Blanket removal was fast but lost real tags.

## Experiments Tried

### 1. No Compact Trace Baseline

Case:

- `no_compact_primary16`

Representative results:

| case | detections | detect p95 ms | roi p95 ms |
|---|---:|---:|---:|
| `current` | 1348 | 3.953 | 1.525 |
| `no_compact_primary16` | 1345 | 3.071 | 0.846 |

Lost current detections:

- `c3,4`
- `c7,26`
- `cap021,25`
- `m1,29`
- `m2,29`
- `m4,29`
- `m6,22`

This proved disabling compact trace reduced p95, but it lost real visible tags.

### 2. Affine ID Grid Rescue

Cases:

- `idgrid_primary_nosupp`
- `idgrid_after_supp`
- `idgrid_loose_after_supp`
- later strict full-frame variants

First affine batch:

| case | detections | detect p95 ms | roi p95 ms |
|---|---:|---:|---:|
| `current` | 1348 | 4.950 | 2.598 |
| `no_compact_primary16` | 1345 | 3.596 | 0.991 |
| `idgrid_primary_nosupp` | 1349 | 3.818 | 1.207 |
| `idgrid_after_supp` | 1353 | 4.348 | 1.256 |
| `idgrid_loose_after_supp` | 1354 | 4.923 | 2.643 |

Strict affine run:

| case | detections | detect p95 ms | roi p95 ms |
|---|---:|---:|---:|
| `current` | 1348 | 3.402 | 1.300 |
| `no_compact_primary16` | 1345 | 3.048 | 0.888 |
| `idgrid_strict_after_supp` | 1350 | 2.823 | 0.859 |
| `idgrid_strict_primary_nosupp` | 1346 | 2.758 | 0.866 |

Visual verification:

- `m6,22` and `m7,22` looked real.
- `cap010,17`, `cap010,22`, and `cap011,17` looked like real board gaps/current misses.
- Loose partial extras like `c1,7`, `cap016,29`, `cap019,23`, and `g5-cap007,22` were partial/out-of-frame/uncertain, so strict full-frame gating was useful.
- `cap010,28`, `cap011,28`, `m3,29`, and `m5,29` lost by primary-only looked real, so primary-only was not viable as-is.

Repeat-3 strict affine:

| case | detect p95 ms |
|---|---:|
| `current` | 3.559 / 4.074 / 3.510 |
| `no_compact_primary16` | 3.026 / 2.834 / 2.843 |
| `idgrid_strict_after_supp` | 4.445 / 4.226 / 3.622 |

Conclusion: affine grid rescue improved recall, but its p95 win did not hold under repeat validation.

### 3. ROI Box Rescue

I tested ROI-box rescue as a cheap way to produce candidate quads from ROI boxes instead of tracing more pixels.

Result:

- Did not recover the hard current misses.
- Added partial/uncertain edge detections.
- Did not produce a reliable p95 improvement.

Conclusion: not a good branch.

### 4. Dark-Hole Rescue

I tested dark-hole style candidate generation to find missing markers from compact dark regions.

Result:

- Did not recover the hard misses.
- Added overhead and worsened p95.
- Not competitive with grid/homography rescue.

Conclusion: dead end for this p95 goal.

### 5. Homography ID Grid Rescue

Cases:

- `idgrid_strict_homography_after_supp`
- `idgrid_strict_both_after_supp`
- `idgrid_strict_homog_primary_nosupp`

Run `20260616T132405Z_...`:

| case | detections | detect p95 ms | roi p95 ms |
|---|---:|---:|---:|
| `current` | 1348 | 3.953 | 1.525 |
| `no_compact_primary16` | 1345 | 3.071 | 0.846 |
| `idgrid_strict_affine_after_supp` | 1350 | 3.022 | 0.850 |
| `idgrid_strict_homography_after_supp` | 1370 | 2.773 | 0.851 |
| `idgrid_strict_both_after_supp` | 1354 | 3.178 | 1.045 |
| `idgrid_strict_homog_primary_nosupp` | 1369 | 3.409 | 1.245 |

Homography after supplemental was the first strong result:

- 1370 detections vs current 1348.
- detect p95 2.773 ms vs current 3.953 ms in the same run.
- Missing only `cap021,25` vs current.
- Added 26 detections, most of which visually looked like real tags.

Visual verification:

- Sheet: `docs/roi_visual_verification_homography/sheet.png`
- The 26 extras mostly looked like real board tags.
- The one loss, `cap021,25`, also looked real in current.

Conclusion: homography grid rescue is the best structural direction. It gets comparable or better output from less working image data.

### 6. Projected-Corner Homography Rescue

I added:

`FASTEDGE_LIVE_ID_GRID_RESCUE_HOMOGRAPHY_PROJECT_QUADS`

This predicts full marker corners through the homography instead of translating/scaling the nearest detected marker quad.

Run `20260616T133242Z_...`:

| case | detections | detect p95 ms | roi p95 ms |
|---|---:|---:|---:|
| `homog_translated_after_supp` | 1370 | 2.784 | 0.882 |
| `homog_projected_after_supp` | 1371 | 3.042 | 0.881 |
| `homog_projected_primary_nosupp` | 1369 | 2.829 | 0.866 |

Projected-corner homography added one detection in one run, but lost real current detections:

- `m1,29`
- `m2,29`
- `m4,29`

It was also slower than translated homography.

Conclusion: projected-corner rescue was not better than translated-nearest-quad rescue as implemented.

### 7. Boundary-Extrema Ablation

I tested removing boundary-extrema globally.

Run `20260616T133526Z_...`:

| case | detections | detect p95 ms | roi p95 ms |
|---|---:|---:|---:|
| `current` | 1348 | 3.533 | 1.635 |
| `homog_translated_after_supp` | 1370 | 3.291 | 0.941 |
| `homog_translated_no_boundary` | 1371 | 2.323 | 0.511 |
| `homog_translated_no_boundary_primary_nosupp` | 1369 | 2.226 | 0.445 |

No-boundary was very fast, but it lost real current detections:

- `c1,20`
- `cap004,4`
- `cap004,9`
- `cap016,28`
- `cap021,25`

Visual verification:

- Sheet: `docs/roi_visual_verification_translated_no_boundary/sheet.png`
- The five losses were real visible tags.

Conclusion: boundary-extrema cannot be globally disabled. It needs to be conditional.

### 8. Broadened Homography Scales

Case:

- `FASTEDGE_LIVE_ID_GRID_RESCUE_SCALES_X100=80,90,100,110,120,130`
- `FASTEDGE_LIVE_ID_GRID_RESCUE_MAX_QUADS=192`

Run `20260616T133757Z_...`:

| case | detections | detect p95 ms | roi p95 ms |
|---|---:|---:|---:|
| `homog_translated_after_supp` | 1370 | 5.348 | 4.141 |
| `homog_translated_scales_80_130` | 1374 | 6.297 | 3.886 |
| `homog_translated_scales_80_130_no_boundary` | 1372 | 3.651 | 2.507 |

It added detections but still missed `cap021,25` and worsened timing.

Conclusion: not a free fix.

### 9. Adaptive Boundary-Extrema Cap

I added:

`FASTEDGE_LIVE_BOUNDARY_EXTREMA_MAX_HULL_QUADS`

This runs boundary-extrema only when the hull-generated candidate count is at or below a threshold. The idea is to preserve boundary work on frames where hull-only candidates are sparse, and skip it on expensive frames where hull already has enough candidates.

Threshold sweep, run `20260616T134612Z_...`:

| case | detections | detect p95 ms | roi p95 ms | missing vs current |
|---|---:|---:|---:|---|
| `current` | 1348 | 3.748 | 1.649 | none |
| `homog_boundary_always` | 1370 | 2.873 | 0.866 | `cap021,25` |
| `homog_boundary_never` | 1371 | 2.229 | 0.511 | `c1,20`; `cap004,4`; `cap004,9`; `cap016,28`; `cap021,25` |
| `homog_boundary_cap16` | 1372 | 2.332 | 0.607 | `cap004,4`; `cap004,9`; `cap021,25` |
| `homog_boundary_cap27` | 1372 | 2.597 | 0.671 | `cap021,25` |
| `homog_boundary_cap30` | 1372 | 2.442 | 0.671 | `cap021,25` |
| `homog_boundary_cap44` | 1370 | 2.937 | 0.884 | `cap021,25` |
| `homog_boundary_cap60` | 1370 | 2.902 | 0.863 | `cap021,25` |

Visual verification:

- Sheet: `docs/roi_visual_verification_adaptive_boundary_cap27/sheet.png`
- The cap27 extras looked like real board tags.
- The only remaining current loss, `cap021,25`, was real.

Repeat-3 validation, run `20260616T134909Z_...`:

| case | detections | detect p95 ms |
|---|---:|---:|
| `current` | 1348 | 5.427 / 5.424 / 7.361 |
| `homog_boundary_always` | 1370 | 3.331 / 3.322 / 3.305 |
| `homog_boundary_cap27` | 1372 | 2.324 / 2.491 / 2.236 |
| `homog_boundary_cap30` | 1372 | 2.442 / 2.446 / 2.619 |

Conclusion: cap27 is the best current candidate. It preserves the real detections recovered by conditional boundary, adds real homography detections, and is consistently much faster than current and boundary-always.

### 10. Compact Trace Recovery for Remaining `cap021,25`

I tested whether restoring compact trace could recover the only remaining current loss from cap27.

Run `20260616T135218Z_...`:

| case | detections | detect p95 ms | roi p95 ms | missing vs current |
|---|---:|---:|---:|---|
| `current` | 1348 | 3.556 | 1.386 | none |
| `homog_boundary_cap27` | 1372 | 2.600 | 0.672 | `cap021,25` |
| `homog_cap27_full_compact` | 1374 | 3.499 | 1.414 | `cap014,10`; `cap014,15`; `cap018,28` |
| `homog_cap27_selective_rank6` | 1374 | 3.038 | 1.639 | `cap021,25` |
| `homog_cap27_selective_rank10` | 1374 | 4.050 | 1.585 | `cap021,25` |

Full compact did recover `cap021,25`, but it introduced three real current losses:

- `cap014,10`
- `cap014,15`
- `cap018,28`

Visual verification:

- Sheet: `docs/roi_visual_verification_full_compact/sheet.png`
- The compact-trace losses looked real.

Selective compact rank6/rank10 did not recover `cap021,25` and still gave back significant p95.

Conclusion: broad compact trace is not an acceptable way to fix the last miss. The next branch should be a targeted compact fallback for unresolved grid holes rather than general compact tracing.

## Best Current Result

Best current tested branch:

`homog_boundary_cap27`

Core env:

```sh
FASTEDGE_LIVE_BOUNDARY_EXTREMA_MAX_HULL_QUADS=27
FASTEDGE_LIVE_FUSED_PRIMARY_VARIANTS=1
EIDOS_DETECTION_GUARDED_CORNER_SELECT=0
FASTEDGE_LIVE_APPEND_HULL_FROM_CURRENT=1
TRACE_COMPACT_HULL_ONLY=1
FASTEDGE_LIVE_DISABLE_VARIANT_EXTRA_DECODER=1
FASTEDGE_LIVE_TRACE_ROI_MIN_AREA=128
FASTEDGE_LIVE_TRACE_ROI_SPLIT_SIZE=256
FASTEDGE_LIVE_TRACE_ROI_SPLIT_PAD=0
FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=16
FASTEDGE_LIVE_DISABLE_COMPACT_TRACE=1
FASTEDGE_LIVE_ID_GRID_RESCUE=1
FASTEDGE_LIVE_ID_GRID_RESCUE_FULLY_IN_FRAME=1
FASTEDGE_LIVE_ID_GRID_RESCUE_MODEL=homography
```

Repeat-3 result:

| metric | current | cap27 |
|---|---:|---:|
| detections | 1348 | 1372 |
| detect p95 ms | 5.427 / 5.424 / 7.361 | 2.324 / 2.491 / 2.236 |
| missing vs current | none | `cap021,25` |

Cap27 is not perfect because it still loses real `cap021,25`, but it is the strongest tested p95/recall tradeoff.

## Interpretation

The data supports the user's intuition that we can get comparable output from less data:

- Homography rescue uses decoded marker IDs as a compact board representation.
- It predicts missing marker positions and decodes a small number of quads instead of tracing large image regions.
- Adaptive boundary-extrema avoids running a costly geometric source on frames where hull candidates are already sufficient.

This is the most promising path for making p95 much lower. Micro-optimizing the existing full ROI path is unlikely to match the gain from skipping broad ROI work.

## Recommended Next Steps

1. Keep `homog_boundary_cap27` as the current best candidate.
2. Implement a targeted compact fallback for unresolved grid holes like `cap021,25`, not a full compact-trace restore.
3. Make the fallback operate only after homography rescue identifies a plausible missing ID and only in a small predicted neighborhood.
4. Repeat the same full 78-image CM5 script validation and visual verification for any added/lost detections.
5. If the targeted fallback recovers `cap021,25` without moving p95 materially, run repeat-3 or repeat-5 to confirm stability.

---

# CM5 Fastedge Detector Optimization Summary

## Worktree

All experiments were run from my isolated worktree:

`/tmp/eidos_emit_experiment`

The main checkout was not used for detector code edits or timing experiments. Timing runs used:

`scripts/cm5-fastedge-run.sh`

Before CM5 timing runs I checked for other local and remote detector/build jobs and waited when other agents were active. Runs used the full CM5 78-image corpus:

`/var/lib/helios/eidos-opencv-neon/eidos/stills/local78_20260605`

The manifest had `manifest_rows=79`, meaning 78 images plus the CSV header.

## Key Artifacts

Important run directories:

- `metrics/cm5-fastedge-runs/20260616T123317Z_8743c520649c_bda4c1b4648c_4189715248e1`
- `metrics/cm5-fastedge-runs/20260616T123753Z_8743c520649c_3535c1c6937c_2efba3e62cc2`
- `metrics/cm5-fastedge-runs/20260616T124035Z_8743c520649c_2ae12f9523ea_b239913bd155`
- `metrics/cm5-fastedge-runs/20260616T125638Z_8743c520649c_eaaa2227ec13_741fde258d4f`
- `metrics/cm5-fastedge-runs/20260616T130449Z_8743c520649c_71be95880be3_ea51fd2a3184`
- `metrics/cm5-fastedge-runs/20260616T130844Z_8743c520649c_bddcbf3664eb_dececbb13d6e`
- `metrics/cm5-fastedge-runs/20260616T132007Z_8743c520649c_28d84d8d53f3_e4a81db6ef23`
- `metrics/cm5-fastedge-runs/20260616T132652Z_8743c520649c_edc366280834_edd08037f39b`
- `metrics/cm5-fastedge-runs/20260616T132754Z_8743c520649c_edc366280834_edd08037f39b`
- `metrics/cm5-fastedge-runs/20260616T132955Z_8743c520649c_edc366280834_edd08037f39b`
- `metrics/cm5-fastedge-runs/20260616T134132Z_8743c520649c_edc366280834_edd08037f39b`
- `metrics/cm5-fastedge-runs/20260616T134509Z_8743c520649c_edc366280834_edd08037f39b`

Visual verification sheets:

- `visual_review/overlays/lattice_extra.png`
- `visual_review/overlays/no_compact_missing.png`
- `visual_review/overlays/temporal_search4_extra.png`
- `visual_review/overlays/temporal_search4_missing_rep.png`
- `visual_review/overlays/temporal_search8_extra.png`
- `visual_review/overlays/temporal_search8_missing_rep.png`
- `visual_review/overlays/no_supp_set_diff_sheet.png`
- `visual_review/overlays/temporal_global4_prev2_set_diff_sheet.png`
- `visual_review/overlays/no_primary_variants_set_diff_sheet.png`
- `visual_review/overlays/no_extra_decoder_set_diff_sheet.png`
- `visual_review/overlays/base_only_set_diff_sheet.png`
- `visual_review/overlays/skip_hull_dp_set_diff_sheet.png`
- `visual_review/overlays/active_bbox_no_supp_no_primary_set_diff_sheet.png`

## What Was Tried

### 1. Disable compact trace plus lattice rescue

Cases:

- `no_compact_trace`
- `no_compact_lattice_strict`
- later repeated as `no_compact_lattice`

Representative result:

| Case | Detections | p95 ms | Notes |
|---|---:|---:|---|
| `current` | 1348 | ~3.1-4.3 | Baseline varies by run noise |
| `no_compact_lattice` | 1346 | ~2.5-2.65 | Best early static improvement |

This removed compact trace cost and made trace p95 effectively zero, but it still left ROI/component/hull/boundary/decode work. Visual review showed the missing detections were real visible tags. Extras were mostly plausible tag quads, so they should not be treated as false simply because current missed them.

### 2. No-source lower bound

Cases:

- `no_compact_no_sources`
- `no_compact_no_sources_no_variants`

Results:

| Case | Detections | p95 ms |
|---|---:|---:|
| `no_compact_no_sources` | 0 | 0.765 |
| `no_compact_no_sources_no_variants` | 0 | 0.597 |

This proved the detector skeleton can be sub-ms, but it produces no detections. It is only a lower bound, not a usable path.

### 3. Current-label source

Cases:

- `current_label_sources`
- `current_label_sources_lattice`

Results:

| Case | Detections | p95 ms |
|---|---:|---:|
| `current_label_sources` | 0 | 0.684 |
| `current_label_sources_lattice` | 0 | 0.640 |

This path failed because the label state needed for those sources only exists after work that this branch skipped.

### 4. Dark-hole source

Cases:

- `dark_hole_plus_no_compact`
- `dark_hole_only`
- `dark_hole_only_no_variants`

Results:

| Case | Detections | p95 ms |
|---|---:|---:|
| `dark_hole_plus_no_compact` | 1343 | 5.370 |
| `dark_hole_only` | 246 | 3.638 |
| `dark_hole_only_no_variants` | 238 | 2.989 |

This was a dead end. It rebuilds/labels a mask and either gets slower or loses most detections.

### 5. Temporal lattice fast path

Added experimental temporal state and env flags in `crates/detectors/src/aruco/fastedge.rs`, including:

- `FASTEDGE_LIVE_TEMPORAL_LATTICE`
- `FASTEDGE_LIVE_TEMPORAL_LATTICE_MIN_DETECTIONS`
- `FASTEDGE_LIVE_TEMPORAL_LATTICE_MAX_HAMMING`
- `FASTEDGE_LIVE_TEMPORAL_LATTICE_SEARCH_RADIUS`
- `FASTEDGE_LIVE_TEMPORAL_LATTICE_SEARCH_STEP`
- `FASTEDGE_LIVE_TEMPORAL_LATTICE_MAX_MISSING_FROM_PREVIOUS`
- `FASTEDGE_LIVE_TEMPORAL_LATTICE_GLOBAL_SEARCH`

Independent per-marker search results:

| Case | Detections | p95 ms | Fast-path hits |
|---|---:|---:|---:|
| `temporal_lattice` | 1324 | 3.019 | 4/78 |
| `temporal_lattice_strict24` | 1343 | 2.675 | 2/78 |
| `temporal_search4` | 1297 | 2.833 | 16/78 |
| `temporal_search8` | 1259 | 3.368 | 23/78 |
| `temporal_search8_strict24` | 1300 | 3.125 | 19/78 |

The accepted temporal frames were very fast. For `temporal_search4`, fast frames averaged about `0.230 ms` and maxed at about `0.468 ms`. This proves sub-0.5 ms is possible when the detector can reuse a compact temporal representation.

The problem is quality and coverage. The independent search accepts inconsistent subsets and drops real visible tags. Visual review confirmed representative losses were real tags.

### 6. Global temporal lattice search

I added `FASTEDGE_LIVE_TEMPORAL_LATTICE_GLOBAL_SEARCH=1`, which tests one frame-wide translation at a time instead of independent per-marker translations.

Results:

| Case | Detections | p95 ms | Fast-path hits |
|---|---:|---:|---:|
| `temporal_global4_prev0` | 1346 | 3.266 | 1/78 |
| `temporal_global8_prev0` | 1346 | 3.269 | 1/78 |
| `temporal_global4_prev2` | 1338 | 2.979 | 3/78 |
| `temporal_global4_prev4` | 1331 | 3.027 | 4/78 |
| `temporal_global8_prev2` | 1338 | 3.395 | 3/78 |

Global search fixed most of the quality collapse from independent temporal search, but it triggered too rarely to move p95 enough. Relaxing acceptance increased hits slightly but lost real tags.

### 7. Decoder and variant ablations

Cases:

- `no_supp`
- `no_primary_variants`
- `no_extra_decoder`
- `base_only`

Results:

| Case | Detections | p95 ms | Verdict |
|---|---:|---:|---|
| `no_supp` | 1338 | 2.465 | Faster, but loses real tags |
| `no_primary_variants` | 1345 | 2.673 | No real speed win over better branches |
| `no_extra_decoder` | 1343 | 2.727 | Worse quality, no useful speed win |
| `base_only` | 1318 | 2.749 | Too much quality loss |

Visual review confirmed the rejected branches lose real visible tags. Extras again mostly looked plausible enough that they should not be marked false only due to being extra.

### 8. Hull/boundary geometry ablations

Cases:

- `skip_hull_dp`
- `hull_only`
- `active_bbox_only`
- `skip_hull_when_active`

Results:

| Case | Detections | p95 ms | Verdict |
|---|---:|---:|---|
| `skip_hull_dp` | 1179 | 2.263 | Fast but loses 172 set-level detections |
| `hull_only` | 1346 | 2.564 | Near-quality, modest win |
| `active_bbox_only` | 1346 | 2.499 | Best near-quality static branch |
| `skip_hull_when_active` | 1346 | 2.750 | Worse than `active_bbox_only` |

`skip_hull_dp` was visually reviewed and clearly drops many real visible tags across c/cap/g5/m frames. It is not viable.

### 9. Combination sweep

Cases:

- `active_bbox_no_supp`
- `active_bbox_no_primary`
- `active_bbox_no_supp_no_primary`

Results:

| Case | Detections | p95 ms | Verdict |
|---|---:|---:|---|
| `active_bbox_no_supp` | 1338 | 2.883 | Loses real tags |
| `active_bbox_no_primary` | 1345 | 2.752 | Worse than `active_bbox_only` |
| `active_bbox_no_supp_no_primary` | 1328 | 2.389 | Fastest static branch, but loses real tags |

`active_bbox_no_supp_no_primary` is useful as a lower-speed bound, but not acceptable at current quality.

---

# Trace Compact Replacement / Lattice Rescue Summary

## Worktree

All work for this subsection was done in my isolated worktree:

`/tmp/eidos_trace_compressed_20260616T103353Z`

The main tree was only updated with this summary. The experimental code and artifacts remain in that worktree.

Before each CM5 timing run I checked both local and remote process lists and waited when another agent had an active build or detector run. Timing runs used the full CM5 78-image corpus:

`/var/lib/helios/eidos-opencv-neon/eidos/stills/local78_20260605`

Primary CM5 run archive for the final sweep:

`/tmp/eidos_trace_compressed_20260616T103353Z/metrics/cm5-fastedge-runs/20260616T121912Z_8743c520649c_7e77300b02da_993034a7daf0`

Focused visual diff sheets:

- `/tmp/eidos_trace_compressed_20260616T103353Z/visual_verify/lattice_variant_tiny_121912_diff_sheet.png`
- `/tmp/eidos_trace_compressed_20260616T103353Z/visual_verify/rescue_extra_lattice_121912_diff_sheet.png`

## Goal

The specific target was the detector subsection around `trace_compact_quads`, not the whole detector. The working hypothesis was that full compact contour retrace was too expensive for the p95 budget, and that the detector could recover most of the same information from smaller geometric representations:

- already accepted detections,
- current component boundary/extrema geometry,
- lightweight extrapolated lattice candidates,
- optional small geometry perturbations only for rescue candidates.

## Code Added In The Experimental Worktree

Key experimental file:

`/tmp/eidos_trace_compressed_20260616T103353Z/crates/detectors/src/aruco/fastedge.rs`

Added candidate provenance CSV support:

- `FASTEDGE_LIVE_CANDIDATE_QUADS_CSV`
- candidate sources logged included `trace_compact`, `compressed_aux`, `roi_after_early_dedup`, `base_decode_quads`, `primary_variant_decode_quads`, `supplemental_source_quads`, `supplemental_decode_quads`, `current_boundary_rescue_decode_quads`, `current_boundary_rescue_variant_decode_quads`, `dark_hole_rescue_decode_quads`, and `lattice_rescue_decode_quads`.

Added current-boundary rescue:

- `FASTEDGE_LIVE_CURRENT_BOUNDARY_RESCUE=1`
- `FASTEDGE_LIVE_CURRENT_BOUNDARY_RESCUE_EXTRA_DECODER=1`
- optional variant controls under `FASTEDGE_LIVE_CURRENT_BOUNDARY_RESCUE_VARIANT_*`

Added dark-hole rescue:

- `FASTEDGE_LIVE_DARK_HOLE_RESCUE=1`
- fixed a crash by adding a mask-only materialization helper for the dark-hole helper path.

Added lattice rescue:

- `FASTEDGE_LIVE_LATTICE_RESCUE=1`
- `append_lattice_extrapolated_detection_quads`
- uses accepted hamming-0 detections, pairs similar-size nearby tags, extrapolates one step forward/back, skips centers near existing detections, and decodes those quads.
- fixed a bug where the inner loop returned on `a_index == b_index`, which prevented candidate generation; changed it to `continue`.

Added optional lattice variants:

- `FASTEDGE_LIVE_LATTICE_RESCUE_VARIANTS=1`
- `FASTEDGE_LIVE_LATTICE_RESCUE_VARIANT_EXTRA_DECODER=1`
- variant controls for scales, single-side offsets, corner offsets, translate offsets, split segments, pregate, grid gate, and cap.
- This reuses the existing predecode variant builder/pregate rather than inventing another decoder path.

Support scripts added in the experimental worktree:

- `scripts/cm5-fastedge-run.sh` with `--candidate-quads`
- `scripts/fastedge_candidate_oracle.py`
- `scripts/fastedge_visual_diff_sheet.py`

## Main Timing Results

Final full-78 CM5 sweep:

| Case | Detections | Detect p95 ms | Trace p95 ms | Decode p95 ms | Notes |
|---|---:|---:|---:|---:|---|
| `current` | 1348 | 3.132615 | 1.241112 | 0.665927 | Baseline for this run |
| `no_compact_trace` | 1340 | 3.041662 | 0.000225 | 0.463644 | Removes compact trace but loses 9 set-level detections |
| `lattice_default` | 1360 | 2.656065 | 0.000318 | 0.555288 | Best integration candidate |
| `lattice_extra_persp` | 1360 | 2.744696 | 0.000188 | 0.565919 | No quality gain over lattice default |
| `lattice_extra_sweep7` | 1355 | 2.866719 | 0.000260 | 0.537281 | Regressed quality |
| `lattice_variant_tiny` | 1362 | 2.930572 | 0.000360 | 1.169465 | Recovers `m2,29`, but decode cost too high |
| `rescue_extra_lattice` | 1364 | 3.619689 | 0.000281 | 0.792523 | Best recall, but slower than current in detect p95 |

Set-level diffs versus `current`:

| Case | Missing vs current | Extras vs current |
|---|---|---|
| `no_compact_trace` | `c3,4;c7,26;c8,26;c9,26;cap021,25;m1,29;m2,29;m4,29;m6,22` | `c9,25;j1,25;j4,7` |
| `lattice_default` | `cap021,25;m2,29` | `c3,25;c3,26;c7,25;c8,25;c9,25;j1,25;j4,7;m1,27;m3,27;m5,27;m6,13;m6,18;m6,27;m7,13;m7,22;m7,27` |
| `lattice_extra_persp` | `cap021,25;m2,29` | same 16 extras as `lattice_default` |
| `lattice_extra_sweep7` | `c5,0;c5,18;c5,2;c5,7;cap014,10;cap021,25;m2,29` | same extras plus `c7,1` |
| `lattice_variant_tiny` | `cap021,25` | same 16 extras as `lattice_default` |
| `rescue_extra_lattice` | `m2,29` | same 16 extras as `lattice_default` |

Visual review:

- The 16 extras in `lattice_default`, `lattice_variant_tiny`, and `rescue_extra_lattice` mostly look like real/tag-like crops, not obvious junk.
- `lattice_variant_tiny` recovers `m2,29`, but the manifest note says id 29 in that frame is considered wrong if found because one corner is cut off. That makes it a weak target for default behavior.
- `rescue_extra_lattice` recovers `cap021,25`, but costs too much detector p95 to be the fast default.

## Other Trials And Outcomes

### Current Boundary Rescue

Clean timing run:

`/tmp/eidos_trace_compressed_20260616T103353Z/metrics/cm5-fastedge-runs/20260616T114057Z_8743c520649c_f2a951f24156_75da13708ddb`

| Case | Detections | Detect p95 ms | Trace p95 ms | Decode p95 ms |
|---|---:|---:|---:|---:|
| `current` | 1348 | 3.443534 | 1.268328 | 0.643906 |
| `no_compact_trace` | 1343 | 3.393441 | 0.000299 | 0.542285 |
| `rescue` | 1348 | 4.826723 | 0.000210 | 0.861171 |
| `rescue_extra` | 1349 | 3.637478 | 0.000239 | 0.776628 |
| `rescue_var_tiny` | 1361 | 3.561085 | 0.000204 | 1.123547 |
| `rescue_var_tiny_extra` | 1361 | 3.503913 | 0.000252 | 1.164311 |

Result:

- Boundary rescue can recover quality that plain `no_compact_trace` loses.
- Variant branches recover more but push decode p95 above 1 ms.
- Not the best default fast path.

### Dark-Hole Rescue

Clean timing run:

`/tmp/eidos_trace_compressed_20260616T103353Z/metrics/cm5-fastedge-runs/20260616T115012Z_8743c520649c_3b09ddba6082_74f687eb04ff`

| Case | Detections | Detect p95 ms | Trace p95 ms | Decode p95 ms |
|---|---:|---:|---:|---:|
| `current` | 1348 | 3.637752 | 1.281265 | 0.656717 |
| `dark_default` | 1343 | 4.223104 | 0.000370 | 2.195276 |
| `dark_extra` | 1343 | 4.627018 | 0.000259 | 2.332808 |
| `dark_loose` | 1347 | 4.578291 | 0.000318 | 2.359492 |
| `rescue_extra_dark_loose` | 1353 | 5.225492 | 0.000297 | 2.647427 |

Result:

- Dead end for this budget.
- It did not recover the stubborn misses cleanly and made decode p95 far too high.

### Lattice Candidate Diagnostic

Candidate diagnostic run:

`/tmp/eidos_trace_compressed_20260616T103353Z/metrics/cm5-fastedge-runs/20260616T120609Z_8743c520649c_fdbca5f94b57_02f3f3999623`

This run used candidate logging, so timing was inflated. It was used for geometry diagnosis.

Findings:

- `c3,4`: lattice generated 66 candidates; best center error about 1.03 px, best corner average about 2.10 px.
- `c7,26`: lattice generated 72 candidates; best center error about 0.56-0.90 px, best corner average as low as 1.06 px.
- `m2,29`: lattice generated 18 candidates; best center error about 3.81 px, corner average about 4.39 px.

Result:

- Lattice geometry is good enough for several misses.
- `m2,29` is on the edge; small geometry variants can recover it, but with too much decode cost and questionable manifest desirability.

### Lattice Clean Timing Before Variants

Clean timing run:

`/tmp/eidos_trace_compressed_20260616T103353Z/metrics/cm5-fastedge-runs/20260616T120734Z_8743c520649c_fdbca5f94b57_02f3f3999623`

| Case | Detections | Detect p95 ms | Trace p95 ms | Decode p95 ms |
|---|---:|---:|---:|---:|
| `current` | 1348 | 3.736356 | 1.273788 | 0.653951 |
| `no_compact_trace` | 1343 | 3.170670 | 0.000320 | 0.512255 |
| `lattice_default` | 1360 | 3.255366 | 0.000358 | 0.575808 |
| `lattice_grid` | 1359 | 3.029508 | 0.000426 | 0.543844 |
| `rescue_extra_lattice` | 1364 | 3.255886 | 0.000185 | 0.848840 |
| `rescue_extra_lattice_grid` | 1363 | 3.010144 | 0.000167 | 0.819081 |

Result:

- Grid-gated lattice dropped `c3,4`; non-grid lattice was better for recall.
- `rescue_extra_lattice` gave best recall but higher decode cost.
- This led to the final variant experiment.

## Conclusion

The branch most worth carrying into the full new detector is:

`FASTEDGE_LIVE_DISABLE_COMPACT_TRACE=1 FASTEDGE_LIVE_LATTICE_RESCUE=1 FASTEDGE_LIVE_LATTICE_RESCUE_MAX_QUADS=96`

Why:

- It eliminates the expensive `trace_compact_quads` path for this subsection.
- In the final full-78 run, trace p95 dropped from `1.241112 ms` to `0.000318 ms`.
- Detector p95 improved from `3.132615 ms` to `2.656065 ms`.
- It produced more detections than current in the set-level comparison, with visual extras that mostly look real/tag-like.
- It is much cheaper than boundary rescue, dark-hole rescue, or variant-heavy rescue.

What should not be default:

- `dark_hole_*`: too slow, decode p95 above 2 ms.
- `lattice_extra_sweep7`: quality regression.
- `lattice_variant_tiny`: useful diagnostic and recovers `m2,29`, but decode p95 is `1.169465 ms`.
- `rescue_extra_lattice`: best recall but detect p95 is `3.619689 ms`, slower than current in the final run.

Recommended integration shape:

- Add a compact lattice rescue after base decode when compact trace is disabled.
- Keep the candidate cap low, around 96 in this dataset.
- Do not run geometry variants on all lattice candidates by default.
- Keep variant rescue behind a narrow targeted flag or a later smarter gate, such as only on frames where expected lattice neighbors are missing and candidate count remains tiny.
- Treat extras from this path as candidates for visual/manifest review rather than automatic false positives; the visual sheets suggest many are legitimate tags current missed.

Validation done:

- `cargo check -p eidos-detectors --lib` passed in the experimental worktree with existing warnings.
- `bash -n scripts/cm5-fastedge-run.sh` passed earlier in the experiment.
- The final timing run was on the full 78-image CM5 corpus.

## Timing Breakdown Takeaways

For the better static branches, compact trace is no longer the p95 bottleneck. The remaining time is mostly CPU/work-count bound in:

- ROI/component quad generation
- connected-component run emission and selection
- hull/boundary geometry
- decode/postprocess

Representative `no_compact_lattice` p95 stage costs:

| Stage | p95 ms |
|---|---:|
| `roi_quads_us` | ~0.91 |
| `emit_trace_cc_runs_us` | ~0.70 |
| `decode_post_us` | ~0.45 |
| `append_boundary_extrema_quads_us` | ~0.43 |
| `append_hull_dp_quads_us` | ~0.42 |
| `mask_prep_us` | ~0.30 |

This is not just one bad function. It is spread across the remaining fallback pipeline.

## Best Current Conclusions

Best near-quality static branch:

`FASTEDGE_LIVE_DISABLE_COMPACT_TRACE=1 FASTEDGE_LIVE_LATTICE_RESCUE=1 TRACE_COMPACT_ACTIVE_BBOX_ONLY=1`

Typical result:

- 1346 detections
- p95 around `2.5 ms`
- same set-level delta as the no-compact/lattice branch: 8 missing and 8 extra versus current
- missing detections were visually verified as real tags
- extras were mostly plausible tag quads

Fastest static lower-bound branch tested:

`FASTEDGE_LIVE_DISABLE_COMPACT_TRACE=1 FASTEDGE_LIVE_LATTICE_RESCUE=1 TRACE_COMPACT_ACTIVE_BBOX_ONLY=1 FASTEDGE_LIVE_DISABLE_SUPPLEMENTAL=1 FASTEDGE_LIVE_DISABLE_PRIMARY_VARIANTS=1`

Result:

- 1328 detections
- p95 `2.389 ms`
- visually verified real tag losses, so not acceptable at current quality

## Path To Sub-0.5 ms p95

Static per-frame optimization is unlikely to reach sub-0.5 ms p95 while preserving current quality. The experiments show static branches can probably reach low-2 ms, but the work is still spread across too many necessary per-frame stages.

The only measured sub-0.5 behavior came from temporal/lattice early returns. That means the realistic path to sub-0.5 p95 is a robust compressed representation:

- Track the board/frame using previous detections.
- Estimate a coherent motion model, likely homography or pose, not independent per-tag translations.
- Decode expected marker quads from that model.
- Run full image ROI/CC/hull/decode only on tracking failure.

The current temporal prototypes prove the mechanism can be fast, but they do not cover enough frames and relaxations lose real tags. A better tracker/homography model is the next serious branch.

---

# CM5 Fastedge Decode-Post Work Summary

## Worktree And Test Discipline

My isolated worktree was:

`/tmp/eidos_decodepost_worktree`

All decode-post code edits, builds, and CM5 timing runs for this investigation were done in that worktree. The main tree was only updated with this `detector.md` summary.

All timing runs used the project shell runner:

`scripts/cm5-fastedge-run.sh`

Before CM5 timing runs I checked for other local and CM5-side test processes to avoid colliding with other agents. The local check searched for active `cm5-fastedge-run`, `cm5-one-pass`, detector binaries, `cross build`, and related cargo invocations. The CM5-side check used SSH to inspect matching remote processes and `/tmp` space.

The runs were on the full local78 corpus:

- `CM5_ROOT=/var/lib/helios/eidos-opencv-neon/eidos/stills/local78_20260605`
- archived `dataset_info.txt` recorded `manifest_rows=79`, meaning 78 images plus the CSV header
- manifest SHA256: `e507de131efc76fe2402668a5d046e6a24a2bee82897050cb2e11f27cbc52f0b`

## Code Areas Touched In The Worktree

`crates/aruco/src/detect/decode_quad/mod.rs`

- Added exact16 probe-only and window modes: `fixed128-only`, `minmax-only`, `minmax3-only`, `minmax5-only`, `minmax7-only`, `both-only`, `both5-only`, `both7-only`.
- Added `exact16_lookup_minmax_threshold_window`.
- Fixed a cfg issue around the rayon parallel adaptive path.

`crates/detectors/src/aruco/fastedge.rs`

- Added `EIDOS_PREDECODE_LINEAR_SEEN=1` for a linear de-dupe experiment.
- Added supplemental fallback recipe knobs:
  - `FASTEDGE_LIVE_SUPPLEMENTAL_FALLBACK_VARIANT_RECIPE`
  - `FASTEDGE_LIVE_SUPPLEMENTAL_FALLBACK_MAX_VARIANTS`
  - `FASTEDGE_LIVE_SUPPLEMENTAL_FALLBACK_SKIP_CENTER_PX`
- Added supplemental skip-detected-center knob:
  - `FASTEDGE_LIVE_SUPPLEMENTAL_SKIP_DETECTED_VARIANTS_CENTER_PX`
- Added reverse/source-window fallback knobs:
  - `FASTEDGE_LIVE_SUPPLEMENTAL_FALLBACK_REVERSE_SOURCE`
  - `FASTEDGE_LIVE_SUPPLEMENTAL_FALLBACK_SOURCE_SKIP`
  - `FASTEDGE_LIVE_SUPPLEMENTAL_FALLBACK_SOURCE_TAKE`

`examples/eidos-detectors/detect_image.rs`

- Used and extended timing/count output around supplemental duplicate behavior and decode-stage decomposition.

Validation in the worktree:

- `cargo fmt --package eidos-detectors --package eidos-examples --package eidos-aruco`
- `cargo check -p eidos-examples --bin eidos_detect_image`
- Check passed with existing warnings.

## Baseline Interpretation

The clean current-ish decode/post p95 was generally in the `0.60-0.70 ms` range across repeated CM5 runs. The exact number moved run to run, but the shape was stable.

Representative internal p95 costs:

| Decode/Post Component | Approx p95 ms |
|---|---:|
| base decode | `0.18-0.21` |
| build supplemental variants | `0.15-0.19` |
| decode supplemental variants | `~0.08` |
| build primary variants | `~0.06` |
| final postprocess | `0.04-0.06` |

The p95 appears CPU/work-count bound from repeated candidate generation, pregate sampling, decode, and post filters over many small candidates. I did not collect hardware performance counters, so I would not call memory bandwidth ruled out, but the observed behavior tracks algorithmic work count much more strongly than bulk memory movement.

## Experiments And Results

### Exact16 Probe-Only / Threshold Windows

Archive:

`metrics/cm5-fastedge-runs/20260616T130036Z_8743c520649c_c1a10b23b843_01e61adcddc5`

Results:

| Variant | Detections | Decode/Post p95 ms | Result |
|---|---:|---:|---|
| current | 1348 | `0.624687` | clean baseline |
| q2/max104/minmax/parallel1 | 1348 | `0.656247` | clean but slower |
| fixed128-only | 643 | `0.504427` | lossy |
| minmax-only | 1284 | `0.463343` | lossy |
| both-only | 1288 | `0.456666` | lossy |
| no-parallel minmax-only | 1284 | `0.453954` | lossy |

Visual check:

`/tmp/eidos_decodepost_probe_only_visual/minmax_only_missing_sheet.png`

Conclusion: bounded/probe-only decode reduces work but drops real visible tags.

Second archive:

`metrics/cm5-fastedge-runs/20260616T130626Z_8743c520649c_b1db2ddce1d3_ebf059a5962c`

Additional results:

- `both7-only`: p95 `0.515348`, missing 16 set items.
- `minmax5-only`: p95 `0.613714`, missing 19 set items.

Conclusion: wider local threshold windows still lost real tags before becoming useful.

### Source Caps, Probe Gates, And Rank

Archive:

`metrics/cm5-fastedge-runs/20260616T131005Z_8743c520649c_b1db2ddce1d3_ebf059a5962c`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| source_probe_h1 | `0.519958` | missing 10, extra 2 |
| best | `0.567804` | clean |
| rank_build64 | `0.644822` | clean but worse |
| source_probe_h3 | `0.661059` | clean but worse |

Conclusion: source caps and simple rank/probe gates either lost real tags or added cost.

### Linear De-Dupe

Archive:

`metrics/cm5-fastedge-runs/20260616T131530Z_8743c520649c_fb73147bc0cf_0fc1ed42453b`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| best | `0.706851` | clean |
| linear_seen | `0.745099` | clean but worse |
| linear_h3 | `0.868356` | clean but worse |
| linear_rank64 | `1.013553` | clean but much worse |

Conclusion: linear seen/de-dupe was rejected. It did not cut p95.

### Smaller Supplemental Recipes

Archive:

`metrics/cm5-fastedge-runs/20260616T131650Z_8743c520649c_fb73147bc0cf_0fc1ed42453b`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| bbox_split_side_para_104 | `0.551780` | 1347 detections, missing `cap016,15` |
| bbox_split_notrans | `0.528905` | missing 14 |
| bbox_split_side_para | `0.600946` | missing `cap016,15` |

Visual check:

`/tmp/eidos_decodepost_fallback_visual/cap016_id15_missing_crop.png`

Conclusion: smaller supplemental recipes can reduce p95 but lost real visible tags.

### Two-Pass Supplemental Fallback

Archive:

`metrics/cm5-fastedge-runs/20260616T132229Z_8743c520649c_c4e33383970e_e51c54094046`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| fallback_default104 | `0.769387` | clean but slower |
| fallback_skip24 | `0.812474` | clean but slower |
| fallback_default52 | not accepted | still missing `cap016,15` |
| fallback_default32 | not accepted | still missing `cap016,15` |

Conclusion: fallback recovered clean output only by adding too much extra work.

### Supplemental Skip Radius

Archive:

`metrics/cm5-fastedge-runs/20260616T132854Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| current | `0.605362` | clean |
| best | `0.652363` | clean but slower |
| skip32 | `0.629952` | clean, no win |
| skip24 | `0.602000` | missing `m7,8` |
| skip48 | not accepted | missing `c7,2;c8,4;m7,18;m7,8` |
| skip56 / skip64 | not accepted | missing real tags, extra `j4,7` |
| skip80 | not accepted | missing 10, extras `j1,25;j4,7` |

Visual check:

`/tmp/eidos_decodepost_skip_radius_visual/skip_radius_set_diff_sheet.png`

Conclusion: skip radius did not produce a clean speedup. Lost tags were visible real tags; some extras looked plausible/real.

### Extra Decoder Decomposition

Archive:

`metrics/cm5-fastedge-runs/20260616T133329Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| current | `0.612720` | clean |
| best | `0.691162` | clean but slower |
| no_variant_extra | `0.567462` | clean, promising |
| no_variant_extra_skip32 | `0.588066` | clean |
| no_base_extra | `0.575012` | missing `c5,18;cap014,10;cap015,15;j1,29` |
| no_all_extra | `0.567191` | same missing 4 |
| no_primary_variants | `0.570932` | missing `cap014,15` |
| no_variant_extra_narrow | `0.683942` | missing `cap016,15` |

Visual check:

`/tmp/eidos_decodepost_extra_parts_visual/extra_parts_set_diff_sheet.png`

Repeat archive:

`metrics/cm5-fastedge-runs/20260616T133603Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Repeated p95 averages:

- current avg decode/post p95: `0.643424` from `0.636397, 0.642045, 0.651831`
- best avg: `0.655953`
- no_variant_extra avg: `0.613850` from `0.645018, 0.563357, 0.633174`

Conclusion: `no_variant_extra` is a modest clean win, but nowhere near the requested `0.3 ms`.

### Primary Variant Budget / Fusion

Archive:

`metrics/cm5-fastedge-runs/20260616T133745Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| current | `0.599689` | clean |
| no_variant_extra | `0.595982` | clean |
| primary8 | `0.647443` | extra `c9,25` |
| primary16 | `0.739883` | extra `c9,25` |
| primary32 | `1.077693` | extras `c8,25;c9,25` |
| primary64 | `1.465497` | extras `c8,25;c9,25` |
| fused_primary | `0.758225` | clean but slower |
| fused_primary16 | `0.921508` | extra `c9,25` |
| no_primary | `0.538889` | missing `cap014,15` |

Conclusion: removing primary variants gets close to a lower bound but loses a real tag. Fusing primary was slower.

### Per-Source Variant Caps

Archive:

`metrics/cm5-fastedge-runs/20260616T134219Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| no_variant_extra | `0.618644` | clean |
| per_source1 | `0.580431` | missing 13, extra 1 |
| per_source2 | `0.554060` | missing 11, extra 2 |
| per_source3 | `0.618919` | missing 8, extra 2 |
| per_source8 | `0.677415` | missing 4, extra 1 |

Visual check:

`/tmp/eidos_decodepost_per_source_visual/per_source8_missing_sheet.png`

Conclusion: distributing variant budget by source cuts some work but loses real tags such as `cap012,28`, `m2,27`, `m7,18`, and `m7,8`.

### Attempt Variant Caps

Archive:

`metrics/cm5-fastedge-runs/20260616T134850Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| current | `0.668206` | clean |
| no_variant_extra | `0.590371` | clean |
| attempt104 | `0.580410` | missing 5, extra `c9,25` |
| attempt128 | `0.601651` | missing 3, extra `c9,25` |
| attempt160 | `0.628313` | missing 2, extra `c9,25` |
| attempt208 | `0.730729` | missing `j4,5`, extra `c9,25` |

Conclusion: attempt caps reduce work but begin losing real tags before they get near target.

### Quantized De-Dupe Sweep

Archive:

`metrics/cm5-fastedge-runs/20260616T135021Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| q0 | `0.596084` | clean |
| q1 | `0.585258` | clean, best small win |
| q2 | `0.633150` | clean but slower |
| q3 | `0.620892` | missing `m2,27` |
| q4 | `0.551776` | missing `cap012,28;m2,27;m7,18` |
| q5 | `0.639627` | missing 7 |

Conclusion: `q1` is the best clean small win. Coarser quantization became lossy.

### Lower-Bound Ablation

Archive:

`metrics/cm5-fastedge-runs/20260616T135139Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| current | `0.612525` | clean |
| clean_common | `0.619347` | clean |
| no_supp | `0.322345` | missing 16 real current tags |
| no_primary_no_supp | `0.250941` | missing 18 |
| base_no_extra_no_supp | `0.262516` | missing 21 |
| base_only | `0.205101` | missing 25 |

Conclusion: `0.3 ms` is physically reachable only when supplemental recovery is removed or replaced. Small optimizations to the current broad supplemental pass are not enough.

### Reduced Supplemental Recipe Matrix

Archive:

`metrics/cm5-fastedge-runs/20260616T135358Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| default_common | `0.588208` | clean |
| no_supp | `0.330479` | missing 16 |
| bbox_only | `0.438127` | missing 16 |
| split_only | `0.605143` | missing 10 |
| split_no_translate | `0.512012` | missing 14 |
| bbox_split | `0.596505` | missing 10 |
| bbox_split_side | `0.618072` | missing 10 |
| bbox_split_side_para | `0.629626` | missing `cap016,15` |
| no_split | `0.575940` | missing 6, extra `j4,7` |
| no_side | `0.661323` | no missing, extra `j1,25` |

Visual check:

`/tmp/eidos_decodepost_recipe_visual/recipe_set_diff_sheet.png`

Conclusion: `no_side` preserves all current tags and adds one plausible/real extra, but it is slower. Faster recipes lost visible real tags.

### No-Side Optimization Sweep

Archive:

`metrics/cm5-fastedge-runs/20260616T135613Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| no_side_104 | `0.600714` | extra real-looking `j1,25` |
| no_side_96 | `0.624354` | missing `m7,8` |
| no_side_80 | `0.557135` | missing `m7,8` |
| no_side_64 | `0.605411` | missing `j4,5;m7,18;m7,8` |
| no_side_52 | `0.566207` | missing `j4,5;m7,18;m7,8` |
| no_side_q3 | `0.604848` | missing `m2,27`, extra `j1,25` |
| no_side_q4 | `0.624569` | missing `cap012,28;m2,27;m7,18`, extra `j1,25` |
| no_side_attempt160 | `0.531974` | missing `j4,5`, extra `c9,25` |
| no_side_attempt208 | `0.742184` | missing `j4,5`, extra `c9,25` |

Visual check:

`/tmp/eidos_decodepost_no_side_visual/no_side_attempt160_set_diff_sheet.png`

Conclusion: fastest no-side variants trade away real tags.

### Capped No-Side Plus Fallback

Archive:

`metrics/cm5-fastedge-runs/20260616T135823Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| no_side_80 | `0.552721` | missing `m7,8` |
| ns80_fb_default16 | `0.662580` | still missing `m7,8` |
| ns80_fb_default32 | `0.664951` | still missing `m7,8` |
| ns80_fb_noside16 | `0.600307` | still missing `m7,8` |
| ns80_fb_noside32 | `0.634516` | still missing `m7,8` |
| no_side_52 | `0.537725` | missing `j4,5;m7,18;m7,8` |

Conclusion: front-loaded fallback added cost and did not reach the missed source/tag.

### No-Side Distributed Budget

Archive:

`metrics/cm5-fastedge-runs/20260616T140017Z_8743c520649c_e3a5d1542c71_9a837f206bee`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| ns80 | `0.574274` | missing `m7,8` |
| ns80_ps1 | `0.505291` | missing 13, extra `j1,25` |
| ns80_ps2 | `0.575376` | missing 11, extra 2 |
| ns80_ps3 | `0.552021` | missing 8, extra 2 |

Conclusion: per-source distribution can cut work but loses too many real tags.

### Reverse Fallback

Archive:

`metrics/cm5-fastedge-runs/20260616T140245Z_8743c520649c_7fb594d3c26e_f8aa3e78ee75`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| no_side_80 | `0.545816` | missing `m7,8` |
| ns80_revfb8 | `0.596198` | missing `m7,8`, extra `j1,25` |
| ns80_revfb16 | `0.595696` | missing `m7,8`, extra `j1,25` |
| ns80_revfb32 | `0.661917` | missing `m7,8`, extras `j1,25;j4,7` |

Conclusion: reverse fallback found tail extras but still did not recover the critical `m7,8` miss.

### Reverse Fallback Skip Radius

Archive:

`metrics/cm5-fastedge-runs/20260616T140407Z_8743c520649c_7fb594d3c26e_f8aa3e78ee75`

Results:

- `revfb8` with skip radii `40`, `24`, and `12` all still missed `m7,8` and added `j1,25`.
- skip radius `0` variants still missed `m7,8`.
- p95 ranged from `0.563995` to `0.640117`.

Conclusion: proximity skip radius was not why `m7,8` was missed.

### Fallback Source Window

Archive:

`metrics/cm5-fastedge-runs/20260616T140637Z_8743c520649c_5324969e18a9_51d5a7833bb7`

Results:

| Variant | Decode/Post p95 ms | Result |
|---|---:|---|
| ns80 | `0.579406` | missing `m7,8` |
| fb_skip0 | `0.644497` | missing `m7,8` |
| fb_skip8 | `0.604553` | missing `m7,8` |
| fb_skip16 | `0.642558` | missing `m7,8` |
| fb_skip24 | `0.572201` | missing `m7,8` |
| fb_skip32 | `0.631625` | missing `m7,8` |
| fb_skip16_take16 | `0.571365` | missing `m7,8` |
| fb_skip24_take16 | `0.593466` | missing `m7,8` |

Conclusion: simple source windows do not recover the critical late `m7,8` case.

## Overall Conclusions

The best clean knobs found in this batch only shave small amounts. `no_variant_extra` and quantized de-dupe around `q1` are worth preserving as minor improvements, but they do not change the p95 class.

The clean lower bound is clear:

- current clean-ish decode/post p95: usually `~0.60-0.70 ms`
- no supplemental p95: `~0.32-0.33 ms`
- base-only style p95: `~0.20-0.26 ms`

That means the target of `0.3 ms` is not blocked by base decode alone. It is blocked by the current supplemental recovery architecture. Removing that recovery reaches the target neighborhood but loses 16 real current tags on the 78-image corpus.

The repeated lossy cases were not abstract manifest disagreements. Visual sheets showed the missed tags were real visible tags, especially cases like `m7,8`, `j4,5`, `cap016,15`, `m7,18`, and `cap012,28`.

The most likely serious path forward is not another broad supplemental micro-optimization. It is replacing the global supplemental pass with a more compressed/rescue-oriented representation:

- Run fast base decode first.
- Keep source-local rescue context rather than generating a broad global supplemental list.
- Stop rescue work as soon as a source produces a valid hit.
- Use a learned or deterministic hard-case ranker for the few sources that historically need rescue.
- Or use temporal/board geometry to predict where specific missing tags should be and run targeted local decode there.

In short: the data says `0.3 ms` is achievable only if supplemental recovery becomes targeted instead of broad. The current branch family can probably be polished into the `0.55-0.60 ms` range cleanly, but not to `0.3 ms` while preserving current detections.

---

## 2026-06-16 Code-Level Speed Pass

This pass focused on the active live detector path and the five remaining engineering targets:

- current-run geometry during direct relabel,
- compact-run materialization removal,
- real zero-copy frame input,
- NEON/run-emission work in mixed cells,
- avoiding variant work that cannot decode.

### Real zero-copy input path

Implemented and verified:

- `LiveFastedgeDetector::detect_luma_arc(Arc<[u8]>)`
- example runner now stores loaded luma as `Arc<[u8]>` and calls `detect_luma_arc`

Result: source setup is no longer a frame copy in the image-suite runner.

CM5 evidence:

- archive: `metrics/cm5-fastedge-runs/20260616T155029Z_8743c520649c_e3f65d730777_ddf7b9d7936b`
- detections: `1362` on all repeats
- `source_setup` p95: `0.003-0.005 ms`
- prior source setup p95 was roughly `0.33-0.35 ms`

Conclusion: this item is fixed for callers that can pass owned luma backing. Borrowed `&[u8]` still uses the copying path.

### NEON/run-emission cleanup

Implemented:

- Converted remaining NEON 16-lane mask walkers in trace/CC run helpers from stack lane arrays to `u16` movemask plus bit-run enumeration.
- Reused live detector scratch for non-fused primary variant generation instead of allocating fresh variant dedupe state.

Build checks:

- `cargo check -p eidos-detectors --lib`
- `cargo check -p eidos-examples --bin eidos_detect_image`

CM5 evidence:

- archive: `metrics/cm5-fastedge-runs/20260616T155921Z_8743c520649c_a838b18ed72f_bc9804171058`
- detections: `1362` on all repeats

| repeat | detect p95 ms | internal p95 ms | emit_trace p95 ms | roi p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|
| r01 | `2.508965` | `2.488777` | `0.742701` | `0.804248` | `0.483704` |
| r02 | `2.926293` | `2.916861` | `0.868116` | `0.794987` | `0.475206` |
| r03 | `2.226152` | `2.211401` | `0.724298` | `0.814576` | `0.459812` |

Conclusion: correctness preserved, but this specific cleanup does not move p95 enough. The hot direct emitter was already mostly movemask-based; the remaining cost is active mixed-cell emission plus row labeling and downstream geometry.

### Direct emitter profiling

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T160054Z_8743c520649c_a838b18ed72f_bc9804171058`

`FASTEDGE_DIRECT_LEAN_PROFILE=1` split the direct emitter into select, emit, and label work.

Aggregated over 72 half-frame records:

| part | avg us | p50 us | p90 us | p95 us | max us |
|---|---:|---:|---:|---:|---:|
| select | `24.3` | `23.4` | `31.2` | `32.2` | `39.3` |
| emit | `188.7` | `174.1` | `296.6` | `341.6` | `381.3` |
| label | `57.6` | `55.0` | `86.8` | `91.3` | `151.8` |

Approximate paired full-frame sums:

| part | avg us | p50 us | p90 us | p95 us | max us |
|---|---:|---:|---:|---:|---:|
| select | `48.6` | `49.3` | `60.8` | `62.7` | `65.3` |
| emit | `377.5` | `348.6` | `552.6` | `555.8` | `725.9` |
| label | `115.2` | `108.9` | `157.6` | `170.3` | `238.8` |

Conclusion: active-cell selection is not the main issue. The remaining emitter target is reducing mixed-cell row emission and row-label work.

### Direct emitter mode sweeps

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T160220Z_8743c520649c_a838b18ed72f_bc9804171058`

All cases preserved `1362` detections across five repeats.

| case | mean detect p95 ms | best | worst | mean roi p95 ms | result |
|---|---:|---:|---:|---:|---|
| base | `2.303` | `2.062` | `2.623` | `0.730` | current default before full-span promotion |
| fixedgap2 | `2.347` | `2.110` | `2.497` | `0.739` | not stable |
| oct | `2.295` | `2.171` | `2.366` | `0.702` | small, not decisive |
| fullspans | `2.256` | `2.217` | `2.351` | `0.711` | best mean p95 in this sweep |
| fixed_full | `2.472` | `2.145` | `3.162` | `1.023` | not promotable |
| oct_full | `2.527` | `2.293` | `2.773` | `0.770` | not promotable |

Action taken:

- Promoted `FASTEDGE_DIRECT_LEAN_FULL_SPANS=1` into live defaults.

Fresh default-build evidence:

- archive: `metrics/cm5-fastedge-runs/20260616T160406Z_8743c520649c_fa42862cab01_7785e375b0c4`
- binary: `7785e375b0c4593864468c636edd3fc9825127be29a04b4bfac4d5dfca1128f8`
- detections: `1362` on all five repeats
- detect p95 range: `2.319669-2.757232 ms`

Same-binary default-vs-off comparison:

- archive: `metrics/cm5-fastedge-runs/20260616T160427Z_8743c520649c_fa42862cab01_7785e375b0c4`

| case | detections | mean detect p95 ms | best | worst |
|---|---:|---:|---:|---:|
| default full-spans | `1362` | `2.336` | `2.237` | `2.386` |
| full-spans off | `1362` | `2.354` | `2.027` | `2.542` |

Conclusion: full-span packing is only a small win, but it is quality-neutral and reduces work on full cells. It is not enough to change the p95 class.

### Current-run geometry / compact materialization

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T160507Z_8743c520649c_fa42862cab01_7785e375b0c4`

Cases:

- `base`
- `directgeom`: `FASTEDGE_DIRECT_RELABEL_GEOM=1 FASTEDGE_APPEND_CURRENT_COMPONENT_BOUNDARY_EXTREMA_QUADS=1`
- `directspan`: `FASTEDGE_DIRECT_RELABEL_GEOM=1 FASTEDGE_APPEND_CURRENT_COMPONENT_BOUNDARY_EXTREMA_QUADS=1 FASTEDGE_CURRENT_BOUNDARY_PER_ROI_SPANS=1`

Mean p95 over three repeats:

| case | detections | detect p95 ms | roi p95 ms | hull p95 ms | boundary p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|---:|
| base | `1362` | `2.470` | `0.718` | `0.368` | `0.318` | `0.488` |
| directgeom | `1361` | `2.293` | `0.563` | `0.354` | `0.127` | `0.461` |
| directspan | `1362` | `2.356` | `0.534` | `0.353` | `0.128` | `0.591` |

Set diffs against base:

| case | missing | extra |
|---|---|---|
| directgeom | `c9,10`; `g5-cap005,5` | `c7,1`; `cap021,25` |
| directspan | `c9,10`; `g5-cap001,15`; `g5-cap005,5` | `c7,1`; `cap021,25`; `g5-cap002,19` |

Per-ROI current-boundary check:

- archive: `metrics/cm5-fastedge-runs/20260616T160556Z_8743c520649c_fa42862cab01_7785e375b0c4`
- `FASTEDGE_CURRENT_BOUNDARY_PER_ROI=1`
- detections: `1338`
- boundary p95: `0.995549 ms`
- result: rejected

Conclusion:

- Direct current geometry is still the best structural speed path because it cuts boundary p95 from about `0.318 ms` to about `0.127 ms` and reduces ROI p95.
- It is not promotable because it changes the detection set.
- Span/per-ROI localization does not solve the quality gap. The missing `c9,10` and `g5-cap005,5` likely need a different current-run candidate model, not naive ROI-local extrema.

### Current status

Completed in this pass:

- real owned zero-copy frame path for the example/live image runner,
- NEON bitmask cleanup for remaining stack-lane walkers,
- non-fused primary variant scratch reuse,
- full-cell span packing promoted as a small default win,
- current-geometry retested and documented with set diffs.

Still incomplete:

- current-run geometry must recover the exact base detection set before compact materialization can be removed,
- `materialize_compact_runs` still costs roughly `0.10 ms` p95 in the base path,
- `emit_trace_cc_runs` still has a p95 class around `0.7-0.9 ms`,
- `decode_post` remains around `0.46-0.52 ms` p95 with the current supplemental architecture.

Next best path:

1. Add candidate-source diagnostics for the two hard current-geometry misses: `c9,10` and `g5-cap005,5`.
2. Identify whether base gets them from compact boundary, hull, supplemental variants, or lattice.
3. Build a current-run source that reproduces only that useful geometry without broad per-ROI scans.
4. Once set parity is achieved, enable direct relabel geometry and remove compact materialization from the default path.

### Source ablation after current-geometry miss

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T160924Z_8743c520649c_fa42862cab01_7785e375b0c4`

This run reused the verified binary `7785e375b0c4593864468c636edd3fc9825127be29a04b4bfac4d5dfca1128f8`.
The harness exited before final local summary generation, but the completed remote artifacts were recovered for
`base`, `no_boundary`, `no_hull`, `no_lattice`, and `no_supp`.

| case | detections | detect p95 ms | mask p95 ms | roi p95 ms | hull p95 ms | boundary p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| base | `1362` | `2.383` | `0.290` | `0.767` | `0.367` | `0.326` | `0.495` |
| no_boundary | `1316` | `2.586` | `0.324` | `0.900` | `0.378` | `0.002` | `0.332` |
| no_hull | `1193` | `2.127` | `0.310` | `0.586` | `0.005` | `0.430` | `0.393` |
| no_lattice | `1344` | `2.327` | `0.389` | `0.737` | `0.370` | `0.315` | `0.454` |
| no_supp | `1359` | `2.094` | `0.329` | `0.769` | `0.406` | `0.328` | `0.330` |

Important set diffs against base:

- `no_boundary` loses `c9,10` and `g5-cap005,5`, plus many other hard detections.
- `no_hull` loses a large portion of the hard set (`169` detections).
- `no_lattice` loses `18` detections.
- `no_supp` loses only `cap010,28`, `cap011,28`, and `cap016,15`.

Conclusion:

- Compact boundary is quality-critical, including the two current-geometry misses.
- Hull is also quality-critical and cannot be removed.
- Supplemental variants are the best code-level target for reducing broad wasted work: the path costs about
  `0.16-0.20 ms` p95 in decode-side work but only contributes three detections over this base.
- The next structural win remains replacing compact boundary/hull with equivalent geometry produced during
  current-run relabel, but the replacement must preserve boundary detections exactly enough to keep `c9,10`
  and `g5-cap005,5`.

### Supplemental variant cap/pregate sweep

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T161125Z_8743c520649c_fa42862cab01_7785e375b0c4`

Same verified binary. One repeat per case.

| case | set diff vs base | detect p95 ms | decode p95 ms | supplemental build p95 ms | supplemental decode p95 ms |
|---|---|---:|---:|---:|---:|
| base | none | `2.145` | `0.474` | `0.109` | `0.067` |
| no_primary | missing `c5,5`; `cap014,15` | `2.508` | `0.376` | `0.113` | `0.069` |
| supp40 | missing `cap010,28` | `2.956` | `0.439` | `0.078` | `0.035` |
| supp20 | missing `cap010,28`; `cap016,15` | `2.528` | `0.401` | `0.057` | `0.019` |
| supp10 | missing `cap010,28`; `cap011,28`; `cap016,15` | `2.118` | `0.391` | `0.036` | `0.010` |
| supp_strict | none | `2.204` | `0.516` | `0.174` | `0.065` |

Conclusion:

- Simple supplemental cap reduction is not safe; it immediately drops real detections.
- Stricter pregate can preserve the set in one repeat, but it was slower in this run because it retained enough
  source quads to increase variant construction cost.
- A useful optimization here needs to change the construction algorithm, not just lower caps: generate fewer,
  better supplemental quads from geometry/evidence before the expensive variant expansion.

### Supplemental source-near-detection filter

Code change:

- Added gated `FASTEDGE_LIVE_SUPPLEMENTAL_FILTER_SOURCE_NEAR_DETECTIONS=1`.
- It filters supplemental source quads against existing hamming-0 detections before source pregate and variant
  expansion. This tests the "skip centers covered by already-good detections earlier" idea from the speed plan.

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T161524Z_8743c520649c_815957d23801_fe994d9a94bc`

Fresh binary:

`fe994d9a94bc00114a910eff466ac080979fbd39011723e49a1672b22da3389c`

Three repeats, exact set parity preserved in all repeats.

| case | detections | mean detect p95 ms | mean decode p95 ms | mean source pregate p95 ms | mean supplemental build p95 ms |
|---|---:|---:|---:|---:|---:|
| base | `1362` | `2.528` | `0.487` | `0.0275` | `0.1035` |
| source-near-detection filter | `1362` | `2.669` | `0.480` | `0.0088` | `0.1017` |

Conclusion:

- Correctness is good: exact detection set parity across all repeats.
- It does reduce supplemental source pregate cost.
- It does not reduce total p95 because filtering adds source-prep work and the variant builder still reaches
  almost the same amount of expansion work. Keep as an experimental probe, not a promoted default.

### Current-run boundary subcomponent attempt

Code change:

- Added gated `FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENTS=1`.
- This rebuilds boundary candidates as subcomponents from the already emitted current runs, without building a
  `CompactRunImage`.
- Tested strict vertical overlap and touch/diagonal overlap via `FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENT_TOUCH=1`.

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T161913Z_8743c520649c_1abee0a2e2cb_79588591814f`

Fresh binary:

`79588591814f4e32967cc835efdde1b470beafa0a4ed6291b1b0c309ae91dd04`

| case | detections | set diff vs base | detect p95 ms | boundary p95 ms | roi p95 ms |
|---|---:|---|---:|---:|---:|
| base | `1362` | none | `2.121` | `0.318` | `0.745` |
| directgeom | `1361` | missing `c9,10`; `g5-cap005,5`; extra `c7,1`; `cap021,25` | `2.014` | `0.130` | `0.454` |
| subcomp strict | `1361` | same missing/extras | `2.949` | `0.805` | `1.232` |
| subcomp touch | `1361` | same missing/extras | `2.817` | `0.749` | `1.131` |

Conclusion:

- Rebuilding subcomponents from current runs does not recover the two lost direct-geometry detections.
- It is much slower than both direct current-boundary and compact-boundary.
- Reject this path. The compact/current mismatch is not solved by simple current-run subcomponent splitting.

### Direct-run emission env sweep

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T162026Z_8743c520649c_1abee0a2e2cb_79588591814f`

Same fresh binary as the current-run boundary subcomponent attempt.

| case | set diff vs base | detect p95 ms | mask p95 ms | roi p95 ms | decode p95 ms |
|---|---|---:|---:|---:|---:|
| base | none | `2.196` | `0.333` | `0.666` | `0.463` |
| gap0 | row/corner differences only | `2.236` | `0.306` | `0.759` | `0.463` |
| mixed0 | missing `c5,5`; extras `g5-cap003,15`; `g5-cap005,10`; `g5-cap007,15`; `g5-cap008,6` | `2.250` | `0.295` | `0.736` | `0.480` |
| gap1lut | none | `2.554` | `0.321` | `0.790` | `0.483` |
| gap2 | missing `cap011,22` | `2.207` | `0.386` | `0.648` | `0.473` |
| gap2lut | missing `cap011,22` | `2.229` | `0.352` | `0.652` | `0.490` |
| pregroup | none | `2.213` | `0.305` | `0.733` | `0.467` |
| cache_masks | row/corner differences only | `2.288` | `0.379` | `0.706` | `0.478` |
| oct | none | `2.229` | `0.291` | `0.648` | `0.499` |

Conclusion:

- No simple emission/env toggle is a clean win.
- The promising target remains code-level work in `emit_trace_cc_runs`: reduce scalar transition/run emission
  work with chunk summaries and skip fully empty/uniform chunks before touching per-pixel scalar logic.

### Global source-local variant limits

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T162348Z_8743c520649c_03a5629a885e_87d1203552b3`

Fresh binary:

`87d1203552b34ef076db6459641dd26f0ec5124bd57f82c5bc157fedec1e0711`

| case | set diff vs base | detect p95 ms | roi p95 ms | decode p95 ms |
|---|---|---:|---:|---:|
| base | none | `2.258` | `0.758` | `0.503` |
| srcout4 | missing `c5,5`; `cap010,28`; `cap011,28`; `cap016,15` | `2.470` | `0.784` | `0.458` |
| srcout8 | missing `cap010,28` | `2.266` | `0.737` | `0.476` |
| srcout12 | missing `cap010,28` | `2.314` | `0.712` | `0.492` |
| srcatt16 | missing `cap010,28`; `cap012,28`; extras `g5-cap003,15`; `g5-cap003,19` | `2.209` | `0.676` | `0.525` |
| srcatt24 | same mismatch as `srcatt16` | `2.306` | `0.675` | `0.499` |
| srcout8att24 | same mismatch as `srcatt16` | `2.335` | `0.668` | `0.439` |

Conclusion:

- Global source-local limits perturb primary and supplemental variant behavior.
- They can reduce decode-side work, but not without losing or swapping real detections.
- Rejected globally. The next test is supplemental-only scoping.

### Supplemental-only source-local variant limits

Code change:

- `build_predecode_quad_variants_with_scratch` now accepts explicit per-source output/attempt limits.
- Historical/non-live call sites pass `0, 0`, preserving old behavior.
- Live supplemental variants can opt in with `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_OUTPUT_PER_SOURCE` and
  `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_ATTEMPTS_PER_SOURCE`.

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T162821Z_8743c520649c_65bdcb76bc41_ca0c3a0d2033`

Fresh binary:

`ca0c3a0d20337d3d006d5fac8221d09eaf63b6c1985d2108d6b877602191d5da`

| case | set diff vs base | detect p95 ms | roi p95 ms | decode p95 ms | supplemental build p95 ms | supplemental decode p95 ms |
|---|---|---:|---:|---:|---:|---:|
| base | none | `2.572` | `0.806` | `0.489` | `0.109` | `0.065` |
| supp_srcout8 | missing `cap010,28` | `2.067` | `0.716` | `0.433` | `0.117` | `0.061` |
| supp_srcout12 | missing `cap010,28` | `2.174` | `0.717` | `0.470` | `0.112` | `0.064` |
| supp_srcatt24 | missing `cap010,28` | `2.642` | `0.761` | `0.435` | `0.079` | `0.062` |
| supp_srcout8att24 | missing `cap010,28` | `2.300` | `0.755` | `0.421` | `0.085` | `0.059` |

Exact-set detail:

- Every supplemental-only limit candidate loses `cap010,28`.
- Rows also show the pair `cap010,28`/`cap010,29` collapsing into only `cap010,29`.

Conclusion:

- Supplemental-only limits are safer than global limits, but still fail the exact detection-set rule.
- Do not promote.
- The result is useful diagnostically: `cap010,28` depends on deeper supplemental variant expansion. A speedup
  here needs a targeted construction order that preserves that source, not a blind per-source cap.

### Direct active-cell span cache attempt

Code change:

- Extended `DirectActiveCell` with `x0`/`x1` pixel spans.
- Populated those spans during direct active-cell selection.
- Updated the lean direct-run row emitter and grouped partial-cell helpers to use the stored spans instead of
  repeatedly computing `cell.index * 16` and packed full-span endpoints inside each emitted row.

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T163446Z_8743c520649c_2ca01b175764_50443b948378`

Fresh binary:

`50443b948378fe4c4cf75ecb5e3fcfb98a065bb2a43a495061cdd7972f1a63a2`

Three repeats, exact set parity across repeats: `1362` detections every repeat, no missing or extra set items
relative to `base_r01`.

| repeat | detect p95 ms | emit_trace_cc_runs p95 ms | roi_quads p95 ms | decode_post p95 ms |
|---|---:|---:|---:|---:|
| base_r01 | `2.300` | `0.664` | `0.658` | `0.492` |
| base_r02 | `2.380` | `0.797` | `0.739` | `0.466` |
| base_r03 | `2.318` | `0.750` | `0.689` | `0.484` |

Conclusion:

- Correctness is preserved.
- This is not a decisive speed win. The p95 range overlaps previous base runs (`~0.66-0.81 ms` for
  `emit_trace_cc_runs`), so storing spans only trims minor address math and does not solve the hot path.
- The remaining code-level work needs to reduce generated run work itself: fewer bitmask-to-run calls, faster
  filled-gap run expansion, or better grouped partial-cell emission. Address bookkeeping is not the bottleneck.

### Direct grouped emission toggle sweep

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T163605Z_8743c520649c_2ca01b175764_50443b948378`

Same fresh span-cache binary:

`50443b948378fe4c4cf75ecb5e3fcfb98a065bb2a43a495061cdd7972f1a63a2`

One repeat per case.

| case | set diff vs base | detect p95 ms | emit_trace_cc_runs p95 ms | roi_quads p95 ms | decode_post p95 ms |
|---|---|---:|---:|---:|---:|
| base | none | `2.187` | `0.638` | `0.756` | `0.476` |
| fixed_gap2 | none | `2.109` | `0.753` | `0.662` | `0.465` |
| pre_oct | none | `2.237` | `0.804` | `0.807` | `0.467` |
| pair_only | row/corner differences only | `2.360` | `0.678` | `0.706` | `0.477` |
| no_pair_any | none | `2.210` | `0.774` | `0.665` | `0.477` |

Conclusion:

- All tested grouped-emission variants preserve the detection set; `pair_only` changes one row/corner record.
- None is a clean `emit_trace_cc_runs` win. The only total-p95 improvement (`fixed_gap2`) comes while the
  measured emission p95 gets worse, so this is likely variance/ROI tail movement rather than real emitter speedup.
- Do not promote these toggles as a speed fix.

### Direct current-boundary compact-four CCL attempt

Hypothesis:

- `CompactRunImage` boundary extraction uses compact CCL four-connectivity over exclusive runs.
- Direct run labeling was connecting exclusive row runs that merely touched at the edge
  (`prev.x1 == run.x0`), which is looser than compact four-connectivity.
- If the current-root boundary mismatch came from over-merged direct roots, a strict compact-style direct
  CCL mode should recover the current-boundary exact set while preserving the materialization skip.

Code change tested:

- Added gated `FASTEDGE_DIRECT_COMPACT_FOUR_CCL=1`.
- In direct current-run CCL and split-band joins, strict mode uses:
  - previous run is before current when `prev.x1 <= run.x0`
  - scan can overlap while `prev.x0 < run.x1`
  - overlap requires `prev.x1 > run.x0 && run.x1 > prev.x0`
- The flag lookup is cached per process so the CM5 timing is not dominated by repeated environment reads.

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T164430Z_8743c520649c_d2e8957297a0_59034b1f4687`

Fresh binary:

`59034b1f468768be2dccf1f3b8a810e5ac60ffd10142f9ffc6a8ed01600b9c7d`

Mean over three repeats:

| case | detections | set diff vs base | detect p95 ms | emit p95 ms | materialize p95 ms | roi p95 ms | boundary p95 ms | decode p95 ms |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| base | `1362` | none | `2.276` | `0.722` | `0.110` | `0.738` | `0.315` | `0.492` |
| directgeom | `1361` | missing `c9,10`; `g5-cap005,5`; extras `c7,1`; `cap021,25` | `2.069` | `0.532` | `0.000` | `0.516` | `0.131` | `0.457` |
| directgeom_fourccl | `1360` | missing `c9,10`; `g5-cap003,10`; `g5-cap005,15`; `g5-cap005,5`; extras `c7,1`; `cap021,25` | `2.164` | `0.503` | `0.000` | `0.503` | `0.131` | `0.464` |

Conclusion:

- Reject `FASTEDGE_DIRECT_COMPACT_FOUR_CCL`.
- The connectivity mismatch was real in the code, but it is not the cause of the direct current-boundary
  exact-set failure. It reduces emitter p95 slightly in this run, but loses two additional real detections.
- The current-boundary quality gap is likely in which auxiliary boundary/hull candidates are generated from
  current roots versus compact components, not just root connectivity.

Follow-up cleanup:

- The rejected strict-CCL branch was removed from the hot direct label path after the run. It was useful as a
  diagnostic, but leaving it in place would add conditionals to the row labeler without giving a valid detector.

### Direct emitter cached-mask / LUT / pregroup sweep

Goal:

- Target `emit_trace_cc_runs` and downstream ROI tails without changing mask thresholds or detection quality.
- All cases below were run on the same CM5 binary as the compact-four diagnostic unless noted.

Cached mixed-cell masks:

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T164626Z_8743c520649c_d2e8957297a0_59034b1f4687`

Binary:

`59034b1f468768be2dccf1f3b8a810e5ac60ffd10142f9ffc6a8ed01600b9c7d`

| case | exact set | detect p95 ms range | roi p95 ms range | decode p95 ms range |
|---|---|---:|---:|---:|
| base | exact | `2.278-2.645` | `0.655-0.984` | `0.468-0.492` |
| `FASTEDGE_DIRECT_LEAN_CACHE_CELL_MASKS=1` | exact | `2.205-2.997` | `0.716-0.962` | `0.479-0.485` |

Conclusion: rejected. It preserves the set but does not improve p95 reliably and has a worse repeat tail.

Gap2-inner LUT:

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T164645Z_8743c520649c_d2e8957297a0_59034b1f4687`

| case | exact set | detect p95 ms range | roi p95 ms range | decode p95 ms range |
|---|---|---:|---:|---:|
| base | exact | `2.204-2.266` | `0.679-0.767` | `0.477-0.483` |
| `FASTEDGE_DIRECT_LEAN_GAP2_INNER_LUT=1` | exact | `2.145-3.709` | `0.688-1.405` | `0.476-0.511` |

Conclusion: rejected. It preserves the set but introduces a bad p95 tail.

Pregroup / oct pending:

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T164702Z_8743c520649c_d2e8957297a0_59034b1f4687`

| case | exact set | detect p95 ms range | emit p95 ms range | roi p95 ms range | decode p95 ms range |
|---|---|---:|---:|---:|---:|
| base | exact | `2.258-2.465` | `0.717-0.769` | `0.661-0.766` | `0.479-0.487` |
| `FASTEDGE_DIRECT_LEAN_PREGROUP=1` | exact | `2.282-2.441` | `0.726-0.866` | `0.668-0.762` | `0.462-0.497` |
| `FASTEDGE_DIRECT_LEAN_PREGROUP=1 FASTEDGE_DIRECT_LEAN_OCT_PENDING=1` | exact | `2.087-2.192` | `0.772-0.798` | `0.670-0.682` | `0.464-0.481` |

This looked promising enough to try as a default.

Promotion verification archive:

`metrics/cm5-fastedge-runs/20260616T164812Z_8743c520649c_83f6b0c443be_b74e754b5056`

Fresh binary:

`b74e754b50564c0ecc69d4d5afb6ec14765feaf9f9171be318f2d7ec59f0e2d1`

| case | exact set | detect p95 ms range | roi p95 ms range | decode p95 ms range |
|---|---|---:|---:|---:|
| promoted default | exact | `2.239-2.976` | `0.637-0.930` | `0.483-0.493` |
| pregroup/oct off | exact | `2.410-2.681` | `0.691-0.817` | `0.476-0.486` |

Conclusion:

- Do not promote pregroup/oct yet. The no-build run was strong, but the fresh promotion run had a worse p95
  repeat (`2.976 ms`), so this is not stable enough to call a speedup.
- The signal is still useful: grouping can reduce ROI tail in some runs while preserving quality. If revisited,
  it should be retested with per-frame attribution to see which frames move between `0.66 ms` and `0.93 ms`
  ROI p95, instead of treating the aggregate p95 as enough evidence.

### Clean current-default timing anchor

After removing the rejected compact-four CCL branch and not promoting pregroup/oct, the current worktree was
rebuilt and timed as the default detector.

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T165105Z_8743c520649c_f9099fbce52a_d61f5cfb4b99`

Fresh binary:

`d61f5cfb4b993842f1022d7a4fe856afe004a93df7341e66e2230a03b0215bfc`

| repeat | detections | detect p95 ms | emit p95 ms | materialize p95 ms | roi p95 ms | hull p95 ms | boundary p95 ms | decode p95 ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| r01 | `1362` | `2.298` | `0.796` | `0.106` | `0.732` | `0.358` | `0.315` | `0.484` |
| r02 | `1362` | `2.173` | `0.840` | `0.109` | `0.724` | `0.386` | `0.316` | `0.452` |
| r03 | `1362` | `2.254` | `0.729` | `0.098` | `0.719` | `0.369` | `0.316` | `0.494` |

Current bottleneck summary:

- `emit_trace_cc_runs` remains a `~0.73-0.84 ms p95` class cost.
- Compact materialization remains `~0.098-0.109 ms p95`.
- Current compact-boundary remains `~0.315-0.316 ms p95`.
- `decode_post` remains `~0.45-0.49 ms p95`.

This confirms the default detector is stable after the rejected experiments, but the main target has not moved:
the next real win still needs either exact-set-safe current-boundary replacement or a deeper direct emitter rewrite.

### 2026-06-16 CM5 SIMD/Data-Motion Follow-Up

Goal:

- Continue the deep CM5 pass after PMU showed high IPC, low branch misses, and backend/data movement pressure.
- Only promote changes that preserve the exact detection set on the 78-image CM5 suite.

Accepted default:

- `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_ATTEMPTS_PER_SOURCE` was lowered from `12` to `8`.
- This does not change mask/ROI/quad generation. It only caps supplemental decode attempts per source earlier,
  reducing avoidable decode work after the base and primary passes already found the same tag set.

Fresh build verification:

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T203122Z_8743c520649c_c5bedba988f6_5286c86c2deb`

Fresh binary:

`5286c86c2deb4651912e14682171425349ab915e0df03a0aea3af868cfb6d207`

Source archive hash:

`c5bedba988f6`

| repeat | detections | detect p95 ms | mask p95 ms | roi p95 ms | hull p95 ms | boundary p95 ms | decode p95 ms | post p95 ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| r01 | `1362` | `1.982` | `0.306` | `0.555` | `0.276` | `0.307` | `0.393` | `0.095` |
| r02 | `1362` | `2.088` | `0.292` | `0.555` | `0.281` | `0.307` | `0.380` | `0.087` |
| r03 | `1362` | `2.087` | `0.293` | `0.547` | `0.300` | `0.308` | `0.401` | `0.083` |
| r04 | `1362` | `1.815` | `0.382` | `0.541` | `0.296` | `0.306` | `0.437` | `0.089` |
| r05 | `1362` | `1.849` | `0.309` | `0.547` | `0.278` | `0.312` | `0.384` | `0.087` |

Same-binary A/B:

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T203141Z_8743c520649c_c5bedba988f6_5286c86c2deb`

| case | exact set | avg ms | p50 ms | p90 ms | p95 ms | p99 ms | max ms | mask p95 | roi p95 | boundary p95 | decode p95 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| default attempts `8` | yes | `1.180` | `1.253` | `1.631` | `1.842` | `2.316` | `2.378` | `0.306` | `0.561` | `0.326` | `0.374` |
| forced attempts `12` | yes | `1.218` | `1.262` | `1.713` | `2.002` | `2.386` | `2.488` | `0.342` | `0.577` | `0.312` | `0.416` |
| attempts `8` + skip bounds prefill | yes | `1.193` | `1.257` | `1.693` | `1.880` | `2.490` | `2.710` | `0.293` | `0.555` | `0.313` | `0.376` |
| attempts `12` + skip bounds prefill | yes | `1.187` | `1.251` | `1.644` | `1.888` | `2.375` | `2.833` | `0.339` | `0.553` | `0.309` | `0.384` |

Conclusion:

- Keep the attempts `8` default. It preserved the exact set and beat forced old attempts `12` in the same-binary A/B.
- Do not promote `FASTEDGE_DIRECT_RELABEL_SKIP_BOUNDS_PREFILL=1`; exact, but no clear win with attempts `8`.

Current-boundary replacement sweep:

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T202340Z_8743c520649c_b58a3c05977b_b1d2ff0be903`

| case | set result | detect p95 ms | roi p95 ms | boundary p95 ms | decode p95 ms | note |
|---|---|---:|---:|---:|---:|---|
| current | exact `1362` | `1.866` | `0.553` | `0.312` | `0.406` | baseline |
| current geom | missing `c9,10`; `g5-cap005,5`; extras `c7,1`; `cap021,25` | `1.898` | `0.460` | `0.133` | `0.375` | faster boundary, invalid |
| current geom bbox-all-runs | missing `j1,25`; no extras | `2.363` | `0.543` | `0.215` | `0.420` | closest quality, slower |
| current geom per-ROI spans | missing `c9,10`; `cap004,14`; `g5-cap001,15`; `g5-cap005,5`; extras `c7,1`; `cap010,28`; `cap021,25`; `g5-cap002,19` | `2.473` | `0.450` | `0.131` | `0.508` | zero materialization, invalid |

Conclusion:

- Do not promote current-boundary replacement yet.
- The cheap current-run boundary source proves the boundary cost can be cut, but it still shifts a few stable tags.
  The next useful path is parity work on the current-boundary candidate geometry, not more broad env sweeps.

Emitter/grouping follow-up:

CM5 archives:

- `metrics/cm5-fastedge-runs/20260616T202951Z_8743c520649c_b58a3c05977b_b1d2ff0be903`
- `metrics/cm5-fastedge-runs/20260616T203227Z_8743c520649c_c5bedba988f6_5286c86c2deb`

Exact but not promoted:

- `FASTEDGE_DIRECT_LEAN_PREGROUP=1`
- `FASTEDGE_DIRECT_LEAN_PREGROUP=1 FASTEDGE_DIRECT_LEAN_OCT_PENDING=1`
- `FASTEDGE_DIRECT_LEAN_PREGROUP=1 FASTEDGE_DIRECT_LEAN_FIXED_GAP2_INNER=1`
- `FASTEDGE_DIRECT_LEAN_CACHE_CELL_MASKS=1`
- `FASTEDGE_DIRECT_LEAN_GAP2_INNER_LUT=1`
- `FASTEDGE_DIRECT_LEAN_PAIR_ANY_PENDING=0`
- `FASTEDGE_DIRECT_LEAN_QUAD_MIN=4`
- `FASTEDGE_DIRECT_LEAN_QUAD_PENDING=0`
- `FASTEDGE_DIRECT_LEAN_PAIR_PENDING=0 FASTEDGE_DIRECT_LEAN_QUAD_PENDING=0`
- `FASTEDGE_DIRECT_LEAN_GAP2_INNER=0`
- `FASTEDGE_DIRECT_LEAN_FULL_SPANS=0`
- `FASTEDGE_DIRECT_RUN_MERGE_GAP=0`

Best-looking but still rejected:

- `FASTEDGE_DIRECT_LEAN_QUAD_MIN=4` was exact and measured `1.838 ms` p95 versus current `1.854 ms` in one 3-repeat
  run, but the margin is below observed CM5 noise.
- `FASTEDGE_DIRECT_LEAN_CACHE_CELL_MASKS=1` had one low aggregate p95, but changed output row geometry and had a
  bad max tail, so it is not a safe promotion.

Performance interpretation:

- The emitter already uses NEON for 16-byte row masks and has grouped 32/64-bit paths.
- The remaining p95 floor is not one missing obvious NEON intrinsic. It is the combined cost of active-cell row
  emission, run-to-label work, current hull generation, compact boundary extrema, and decode variants.
- Highest-value next work remains structural: make the cheap current-run boundary path exact, or merge candidate
  geometry so compact materialization and boundary extrema are not repeated work.

### 2026-06-16 CM5 SIMD/Data-Motion Continuation

Goal:

- Keep pushing the CM5 detector toward lower p95 without weakening the 78-image detection set.
- Focus on SIMD/data-motion friendly changes: avoid repeated run scans, reduce boundary/hull work, and cap decode
  work only when exact-set safe.

Fresh/current binary used for these sweeps:

`5286c86c2deb4651912e14682171425349ab915e0df03a0aea3af868cfb6d207`

#### Hull and trace-processing sweeps

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T204118Z_8743c520649c_c5bedba988f6_5286c86c2deb`

| case | set result | avg ms | p95 ms | mask p95 | roi p95 | hull p95 | boundary p95 | decode p95 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| current | exact `1362` | `1.184` | `1.847` | `0.339` | `0.550` | `0.291` | `0.310` | `0.375` |
| `TRACE_COMPACT_PROCESS_BY_BBOX_ROWS=1` | exact `1362` | `1.200` | `1.907` | `0.317` | `0.602` | `0.333` | `0.308` | `0.403` |
| `TRACE_COMPACT_ACTIVE_EARLY_SAMPLE=1` | exact `1362` | `1.204` | `1.896` | `0.348` | `0.552` | `0.292` | `0.308` | `0.387` |
| hull row/sample reductions | invalid | `1.165-1.260` | `1.822-2.077` | varies | varies | lower in some cases | varies | varies |

Rejected:

- `TRACE_COMPACT_HULL_EARLY_SAMPLE=1` and active+hull early sampling changed the detection set.
- `FASTEDGE_LIVE_HULL_DP_MAX_SAMPLED_ROWS=16/24` and `FASTEDGE_LIVE_HULL_DP_ROW4_MAX_ROWS=16/24` reduced some
  hull work but lost real detections.
- Bbox-row processing was exact but slower.

#### Prebuilt geometry / chain reuse

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T204248Z_8743c520649c_c5bedba988f6_5286c86c2deb`

| case | set result | avg ms | p95 ms | mask p95 | roi p95 | hull p95 | boundary p95 | decode p95 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| current | exact `1362` | `1.183` | `1.888` | `0.309` | `0.551` | `0.285` | `0.310` | `0.378` |
| relabel chains + extrema | exact `1362` | `1.191` | `1.856` | `0.322` | `0.575` | `0.295` | `0.310` | `0.384` |
| relabel geom | exact `1362` | `1.230` | `1.979` | `0.316` | `0.486` | `0.250` | `0.311` | `0.406` |
| prebuild geom | exact `1362` | `1.397` | `2.474` | `0.324` | `0.473` | `0.203` | `0.311` | `0.391` |
| span extrema only/plus | invalid | `1.057-1.085` | `1.752-1.900` | varies | lower | varies | lower | lower |

Conclusion:

- Full prebuilt geometry proves hull p95 can be reduced, but it moves more cost into run emission/prep and worsens
  total p95.
- `relabel_chains_ext` is exact and slightly lower in this one aggregate, but the margin is below CM5 noise; do not
  promote.
- Span-extrema shortcuts are not quality-safe.

#### Boundary-source removal and current-boundary parity

CM5 archives:

- `metrics/cm5-fastedge-runs/20260616T204423Z_8743c520649c_c5bedba988f6_5286c86c2deb`
- `metrics/cm5-fastedge-runs/20260616T204630Z_8743c520649c_c5bedba988f6_5286c86c2deb`
- `metrics/cm5-fastedge-runs/20260616T204745Z_8743c520649c_c5bedba988f6_5286c86c2deb`

Boundary removal/caps:

| case | set result | avg ms | p95 ms | boundary p95 |
|---|---|---:|---:|---:|
| current | exact `1362` | `1.198` | `1.887` | `0.312` |
| no boundary | invalid, `1316` | `0.885` | `1.601` | `0.000` |
| boundary cap 16 | invalid, `1337` | `1.017` | `1.692` | `0.252` |
| boundary cap 8 | invalid, `1322` | `0.944` | `1.667` | `0.120` |

Current-boundary replacement:

| case | set result | avg ms | p95 ms | roi p95 | boundary p95 | note |
|---|---|---:|---:|---:|---:|---|
| current | exact `1362` | `1.186` | `1.869` | `0.550` | `0.312` | baseline |
| current geom | missing `c9,10`; `g5-cap005,5`; extras `c7,1`; `cap021,25` | `1.217` | `2.262` | `0.599` | `0.132` | cheap but invalid |
| current bbox-all-runs | missing `j1,25`; no extras | `1.255` | `2.176` | `0.535` | `0.214` | closer but invalid |
| current supplement bbox-all-runs | missing `j1,25`; extra `cap021,25` | `1.354` | `2.704` | `0.743` | `0.249` | count matches but set is swapped |

Post gates:

- Enabling final geometry cleanup and/or the fast FP gate on the supplement-bbox path did not fix the set swap:
  `j1,25` remains missing and `cap021,25` remains extra.

Conclusion:

- Compact boundary remains quality-critical.
- The promising replacement is not ready: the cheap current boundary path still shifts stable detections.
- The current-bbox path is diagnostically useful because it has no extra but misses `j1,25`; the supplement path
  restores the two `current_geom` misses but adds `cap021,25` and still misses `j1,25`.
- Next code-level work should be a parity fix for current-run boundary geometry, specifically explaining why compact
  boundary finds `j1,25` while current bbox-all-runs does not, without creating the `cap021,25` extra.

#### Decode caps

CM5 archive:

`metrics/cm5-fastedge-runs/20260616T204501Z_8743c520649c_c5bedba988f6_5286c86c2deb`

| case | set result | avg ms | p95 ms | decode p95 | note |
|---|---|---:|---:|---:|---|
| current | exact `1362` | `1.205` | `1.895` | `0.386` | baseline |
| primary cap 2/4 | invalid, `1360` | `1.111-1.131` | `1.719-1.773` | `0.303-0.338` | misses `c5,5`; `cap012,28` |
| supplemental variants 48/60 | invalid, `1361` | `1.204-1.212` | `1.928-1.961` | `0.372-0.385` | misses `cap004,14` |
| supplemental output 4 | invalid, `1359` | `1.199` | `1.923` | `0.378` | misses `cap004,14`; `cap011,28`; `cap016,15` |
| supplemental attempts 6 | exact `1362` | `1.208` | `1.940` | `0.376` | exact but not faster enough |

Conclusion:

- Decode caps can cut work, but every meaningful cap loses real detections.
- Attempts `6` is exact in this run, but not a stable speed win over the accepted attempts `8` default.

Current actionable direction:

- Do not promote any new env/default from this continuation.
- Keep the accepted supplemental attempts `8`.
- The detector is already using NEON for row comparisons; the remaining SIMD-unfriendly work is variable run
  emission, run labeling, and candidate geometry construction.
- The biggest code-level path is current-boundary parity: replace compact boundary with current-run geometry only
  after matching the compact boundary detections, especially `j1,25`, without admitting `cap021,25`.

### 2026-06-16 CM5 SIMD/Data-Motion Follow-Up

Goal:

- Find a quality-safe code/default change after the deeper SIMD/data-motion review.
- Keep exact detection-set parity at `1362`; do not accept count-only matches.

Accepted change:

- Default `FASTEDGE_LIVE_PARALLEL_QUAD_SOURCES` changed from `1` to `0`.
- Reason: the current detector disables compact trace, so the parallel quad-source branch is mostly scheduling a
  disabled trace side against the aux geometry side. Sequential quad source generation removes that Rayon join/tail
  risk without changing the detector’s evidence sources.

Current-head CM5 verification:

`metrics/cm5-fastedge-runs/20260616T210017Z_8743c520649c_9220007a2a56_34d2c6b16bbb`

| case | repeats | detections | avg ms | p50 ms | p90 ms | p95 ms | p99 ms | max ms | mask p95 | roi p95 | hull p95 | boundary p95 | decode p95 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| current-head default | 5 | `1362` exact | `1.177` | `1.244` | `1.659` | `1.827` | `2.206` | `2.516` | `0.311` | `0.561` | `0.279` | `0.313` | `0.380` |

Supporting A/B:

`metrics/cm5-fastedge-runs/20260616T205745Z_8743c520649c_4114a871ca20_0b7d6341d148`

| case | repeats | detections | avg ms | p50 ms | p90 ms | p95 ms | p99 ms | max ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| old current | 8 | `1362` exact | `1.193` | `1.252` | `1.695` | `1.894` | `2.455` | `2.901` |
| `FASTEDGE_LIVE_PARALLEL_QUAD_SOURCES=0` | 8 | `1362` exact | `1.182` | `1.255` | `1.655` | `1.849` | `2.144` | `2.299` |

Rejected current-boundary experiment:

- Added then removed a root-filtered current-run bbox boundary attempt.
- CM5 archive: `metrics/cm5-fastedge-runs/20260616T205435Z_8743c520649c_4114a871ca20_0b7d6341d148`.
- Result: not quality-safe. It stayed at `1361` and missed `c9,10` plus `g5-cap005,5`, with extras
  `c7,1` and `cap021,25`.
- Interpretation: current-run boundary geometry still does not match compact component boundary geometry. Compact
  boundary remains required until the current-run candidate source is exact-set clean.

Emitter profile:

`metrics/cm5-fastedge-runs/20260616T210108Z_8743c520649c_9220007a2a56_34d2c6b16bbb`

- Built-in `FASTEDGE_DIRECT_LEAN_PROFILE=1` confirms the active path is the specialized lean emitter.
- Average per split band: select `24.191 us`, emit `182.154 us`, label `56.213 us`, total `309.343 us`.
- Slow bands are emit-heavy: worst examples have emit `320-347 us` and label `88-135 us`.
- This means the useful SIMD/data-motion target is still row bitmask/run emission, not tile selection.

Rejected emitter toggles:

`metrics/cm5-fastedge-runs/20260616T210146Z_8743c520649c_9220007a2a56_34d2c6b16bbb`

- `FASTEDGE_DIRECT_LEAN_CACHE_CELL_MASKS=1`, `FASTEDGE_DIRECT_LEAN_PREGROUP=1`,
  `FASTEDGE_DIRECT_LEAN_PREGROUP=1 FASTEDGE_DIRECT_LEAN_FIXED_GAP2_INNER=1`,
  `FASTEDGE_DIRECT_LEAN_OCT_PENDING=1`, `FASTEDGE_DIRECT_LEAN_QUAD_MIN=4`,
  and `FASTEDGE_DIRECT_LEAN_GAP1_LUT=1` were exact but not stable wins.
- `FASTEDGE_DIRECT_LEAN_GAP2_INNER_LUT=1` looked good in a 3-repeat run (`p95 1.766 ms`), but the 8-repeat retest
  tied p95 and worsened tail:
  `metrics/cm5-fastedge-runs/20260616T210232Z_8743c520649c_9220007a2a56_34d2c6b16bbb`.

Current bottleneck summary:

- `emit_trace_cc_runs` remains the largest p95/tail contributor, with slow bands dominated by NEON bitmask-to-run
  emission and run append behavior.
- Compact boundary is still a fixed quality cost around `0.31 ms` p95.
- Decode remains around `0.38 ms` p95 and is exact-set sensitive to caps.

### 2026-06-16 CM5 Reserve/Emitter Follow-Up

Goal:

- Continue code-level speed work without accepting count-only wins or frame/id-specific behavior.
- Keep the current exact detection set at `1362`.

Accepted code edit:

- Added destination `Vec::reserve(...)` before split-band run appends in the direct row-run pipeline.
- This is a data-motion/tail guard only: it does not change mask generation, ROI selection, candidate geometry,
  decode, or postprocessing.

CM5 verification for the edited current head:

`metrics/cm5-fastedge-runs/20260616T210930Z_8743c520649c_149fb2227ab4_c4da7b220e40`

| case | repeats | detections | avg ms | p50 ms | p90 ms | p95 ms | p99 ms | max ms | mask p95 | roi p95 | hull p95 | boundary p95 | decode p95 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| current + reserve | 8 | `1362` exact | `1.170` | `1.254` | `1.639` | `1.858` | `2.152` | `2.343` | `0.329` | `0.571` | `0.290` | `0.317` | `0.376` |

Stage breakdown from that run:

| stage | avg ms | p95 ms |
|---|---:|---:|
| `mask_cell_stats` | `0.136` | `0.288` |
| `mask_prep` | `0.161` | `0.329` |
| `emit_trace_cc_runs` | `0.383` | `0.710` |
| `roi_quads` | `0.368` | `0.571` |
| `append_hull_dp_quads` | `0.167` | `0.290` |
| `append_boundary_extrema_quads` | `0.189` | `0.317` |
| `decode_post` | `0.246` | `0.376` |
| `detect_wall` | `1.170` | `1.858` |

Rejected/neutral retests:

- Relabel offset/lazy bounds:
  `metrics/cm5-fastedge-runs/20260616T210808Z_8743c520649c_9220007a2a56_34d2c6b16bbb`
  - `current`: `1362` exact, p95 `1.899 ms`.
  - `FASTEDGE_DIRECT_DEFER_BOTTOM_LABEL_OFFSET=1 FASTEDGE_DIRECT_RELABEL_LAZY_BOUNDS=1`:
    `1362` exact, p95 `1.928 ms`.
  - Not promoted.
- Pregrouped/SIMD-friendly emitter variants:
  `metrics/cm5-fastedge-runs/20260616T211012Z_8743c520649c_149fb2227ab4_c4da7b220e40`
  - `current`: p95 `1.929 ms`.
  - `FASTEDGE_DIRECT_LEAN_PREGROUP=1`: p95 `1.941 ms`.
  - `FASTEDGE_DIRECT_LEAN_PREGROUP=1 FASTEDGE_DIRECT_LEAN_FIXED_GAP2_INNER=1`: p95 `1.974 ms`.
  - `FASTEDGE_DIRECT_LEAN_PREGROUP=1 FASTEDGE_DIRECT_LEAN_OCT_PENDING=1`: p95 `1.952 ms`.
  - These are exact but not faster; same-cutoff grouping exists but does not move the real p95.
- Decode caps:
  `metrics/cm5-fastedge-runs/20260616T211155Z_8743c520649c_149fb2227ab4_c4da7b220e40`
  - `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_ATTEMPTS_PER_SOURCE=6`: exact `1362`, p95 `1.898 ms`; no speed win.
  - attempts/output `5`: p95 looks similar but invalid, missing `cap011,28` and `cap016,15`.
- Split strategy:
  `metrics/cm5-fastedge-runs/20260616T211254Z_8743c520649c_149fb2227ab4_c4da7b220e40`
  - `current` 2-band: exact, p95 `1.831 ms`.
  - single-band: exact, p95 `2.046 ms`; ROI/hull get slower.
  - four-band/four-auto: exact but p95 `1.954-2.094 ms`; extra split overhead/tails lose on the 2-core cap.

Current read:

- The detector is already using NEON in the row compare/bitmask path.
- The remaining SIMD problem is not the compare itself; it is sparse/variable run emission, root labeling, and fixed
  geometry/decode passes.
- To get a meaningful jump below this level, the next high-value structural work is still replacing or fusing one
  fixed pass while preserving exact detection set:
  current-run boundary parity with compact boundary, or hull/boundary candidate fusion, or a source-aware decode
  cap that keeps `cap011,28` and `cap016,15`.

### 2026-06-16 CM5 Deep Follow-Up After PMU

PMU run:

`metrics/cm5-pmu-runs/20260616T211459Z_8743c520649c`

- Exact set: `1362`.
- `detect_wall`: avg `1.250 ms`, p50 `1.260 ms`, p90 `1.748 ms`, p95 `2.003 ms`,
  p99 `2.195 ms`, max `2.393 ms`.
- PMU read:
  - IPC `2.364`.
  - branch miss `0.187%`.
  - L1D refill `0.865%`.
  - L2D refill `8.972%`.
  - frontend stalls `1.045%` of cycles.
  - backend stalls `19.017%` of cycles.
- Interpretation: not branch-predictor limited and not frontend limited. The remaining problem is backend/data work:
  emitted run volume, component data movement, and fixed geometry/decode passes.

Emitter profile:

`metrics/cm5-fastedge-runs/20260616T211958Z_8743c520649c_149fb2227ab4_c4da7b220e40`

- Average per split band from `FASTEDGE_DIRECT_LEAN_PROFILE=1 FASTEDGE_DIRECT_LABEL_PROFILE=1`:
  - active cells `787.0`, partial cells `712.3`, runs `3741.1`.
  - select `24.1 us`, emit `186.0 us`, label `58.0 us`, total `313.6 us`.
- Worst observed emit band:
  - 1280x960 upper band, active `1515`, runs `6752`, emit `400.194 us`, label `114.370 us`.
- Read: selection/cell gating is cheap. The hot cost is NEON compare result -> variable row runs -> labeling.

CM5 sweeps after PMU:

| run | result |
|---|---|
| `20260616T211711Z_8743c520649c_149fb2227ab4_c4da7b220e40` | `FASTEDGE_DIRECT_LEAN_GAP2=1` variants were not faster and missed `cap011,22`. |
| `20260616T211858Z_8743c520649c_149fb2227ab4_c4da7b220e40` | Disabling hull/boundary is invalid: no-hull drops to `1205`, no-boundary to `1316`. Supplemental cap `4` drops `cap004,14`, `cap011,28`, `cap016,15`. |
| `20260616T212121Z_8743c520649c_149fb2227ab4_c4da7b220e40` | `FASTEDGE_DIRECT_LEAN_BOUNDS=1` is invalid (`1207` detections); disabling fast relabel is slower. |
| `20260616T212242Z_8743c520649c_149fb2227ab4_c4da7b220e40` | gap2-inner LUT/cache-mask variants are exact but not stable wins. Cache looked good once, then tied/worsened on confirmation. |
| `20260616T212431Z_8743c520649c_149fb2227ab4_c4da7b220e40` | ROI pad/area tightening stayed exact; pad4 looked faster in 8 repeats. |
| `20260616T212542Z_8743c520649c_149fb2227ab4_c4da7b220e40` | pad4 confirmation was exact but not faster: current p95 `1.871 ms`, pad4 p95 `1.913 ms`. Not promoted. |
| `20260616T212734Z_8743c520649c_149fb2227ab4_c4da7b220e40` | current-labeled boundary replacement is faster but invalid: misses `c9,10`, `g5-cap005,5`; extras `c7,1`, `cap021,25`. |
| `20260616T213007Z_8743c520649c_149fb2227ab4_c4da7b220e40` | current-hull alone is exact but slower/slightly worse than current. |
| `20260616T213104Z_8743c520649c_149fb2227ab4_c4da7b220e40` | current-boundary + bbox supplement recovers exact `1362` but is slower than current; fast current-boundary remains invalid. |
| `20260616T213211Z_8743c520649c_149fb2227ab4_c4da7b220e40` | primary/supplemental decode caps are invalid. `supp64/supp48` miss `cap004,14`; `primary6` misses one; `primary4` misses `c5,5` and `cap012,28`. |

Current best exact head remains the reserve-edited default path. No new env default was promoted from these sweeps.

Next structural target:

- Make current-labeled boundary produce compact-boundary parity. It is the only tested path that cuts a fixed pass
  enough to matter (`~0.20 ms` boundary p95 vs `~0.31 ms`) while staying close to the exact set.
- The exact parity problem is currently small and stable: recover `c9,10` and `g5-cap005,5`, and avoid `c7,1`
  and `cap021,25`.

### 2026-06-16 CM5 Current-Boundary Selective Supplement Promoted

Implemented and promoted a default exact fast path:

- `FASTEDGE_LIVE_APPEND_HULL_FROM_CURRENT` now defaults on.
- `FASTEDGE_APPEND_CURRENT_COMPONENT_BOUNDARY_EXTREMA_QUADS` now defaults on.
- `FASTEDGE_CURRENT_BOUNDARY_SELECTIVE_BBOX_SUPPLEMENT` now defaults on with
  `FASTEDGE_CURRENT_BOUNDARY_SELECTIVE_MAX_BBOX_AREA=1536`.
- `FASTEDGE_DIRECT_DEFER_BOTTOM_LABEL_OFFSET` now defaults on under its existing guarded
  split-band/relabel conditions.
- `FASTEDGE_DIRECT_RELABEL_SKIP_BOUNDS_PREFILL` now defaults on under its existing guarded
  fast-bounds conditions.

Why it worked:

- The invalid current-boundary path was fast because it reuses extrema computed while labeling current runs instead
  of retracing boundary extrema from compact runs.
- It lost exactness on a small number of dense/tiny components. The full bbox/all-runs supplement recovered them but
  cost too much because it swept every active component.
- The recovery set proved narrow. Area caps below `1536` were invalid at `1361`; `1536` recovered the exact `1362`
  set. That keeps the supplement near the fast current-boundary cost.
- The relabel prep changes avoid bottom-band label mutation and bounds prefill work in the direct split-band path.

Fresh promoted-default CM5 verification:

- Run: `metrics/cm5-fastedge-runs/20260616T214659Z_8743c520649c_bac9dfd3717f_d110c682fade`
- Command shape: fresh build, `--case 'current:'`, no detector env overrides, 10 repeats,
  `RAYON_NUM_THREADS=2`.
- Detection count: exact `1362` on all 10 repeats.
- Detect wall aggregate:
  - avg `1.111 ms`
  - p50 `1.157 ms`
  - p90 `1.568 ms`
  - p95 `1.749 ms`
  - p99 `2.174 ms`
  - max `2.652 ms`
- Stage p95 aggregate:
  - mask prep `0.333 ms`
  - emit trace cc runs `0.682 ms`
  - roi quads `0.485 ms`
  - hull dp `0.294 ms`
  - boundary extrema `0.211 ms`
  - decode/post `0.373 ms`
  - final postprocess `0.057 ms`

Comparison to the immediately prior 10-repeat current/default-style run:

- Prior current run: `metrics/cm5-fastedge-runs/20260616T214443Z_8743c520649c_5226f6b65d83_98ed2d91e2bd`
- Prior current aggregate: avg `1.186 ms`, p95 `1.833 ms`, exact `1362`.
- Promoted default aggregate: avg `1.111 ms`, p95 `1.749 ms`, exact `1362`.
- Main wins:
  - boundary p95 `0.314 -> 0.211 ms`
  - roi quads p95 `0.571 -> 0.485 ms`
  - emit p95 `0.713 -> 0.682 ms`

Remaining bottleneck:

- PMU and join-profile still point at backend/data work in direct run emission. Join profiling showed band generation
  dominates emit time; append/boundary/compress are tiny, relabel/bounds is secondary. Further big wins likely require
  reducing emitted run volume or making the row-run emitter more SIMD/cache friendly.

### 2026-06-16 CM5 SIMD/Scheduling Follow-Up Sweeps

No new default was promoted from this pass.

Useful evidence:

- Direct emitter profile run:
  `metrics/cm5-fastedge-runs/20260616T215606Z_8743c520649c_bac9dfd3717f_d110c682fade`
  showed average split-band cost `350 us`: select `25 us`, row-run emit `210 us`, label `66 us`.
  Worst band was `704 us`: emit `419 us`, label `170 us`. This confirms row-run emission is the largest
  sub-cost inside `emit_trace_cc_runs`.
- Lean label profile run:
  `metrics/cm5-fastedge-runs/20260616T215819Z_8743c520649c_bac9dfd3717f_d110c682fade`
  showed `269362` row runs and `256620` overlaps, but only `7869` union/find calls. Labeling cost is mostly
  scanning emitted runs, not union-find itself.

Rejected exact/no-win sweeps:

- Existing lean row-run variants:
  `metrics/cm5-fastedge-runs/20260616T215639Z_8743c520649c_bac9dfd3717f_d110c682fade`.
  Cache masks, fixed gap2-inner, oct grouping, gap2-inner LUT, quad-min changes: exact where applicable but no
  stable p95 improvement. `FASTEDGE_DIRECT_LEAN_GAP2=1` dropped to `1361`.
- Cell-grid NEON variants:
  `metrics/cm5-fastedge-runs/20260616T215514Z_8743c520649c_bac9dfd3717f_d110c682fade`.
  `FASTEDGE_CELL16_STATS_HOT4`, pair/quad cell16, and parallel cell16 all kept `1362` but were not faster.
- Hull shortcuts:
  `metrics/cm5-fastedge-runs/20260616T215846Z_8743c520649c_bac9dfd3717f_d110c682fade`.
  Span-extrema shortcuts were faster but invalid (`1322` or `1261` detections). Row sample/large-row tweaks stayed
  exact but did not improve p95.
- Scheduling/task-shape sweep:
  `metrics/cm5-fastedge-runs/20260616T220134Z_8743c520649c_bac9dfd3717f_1714d53325a0`.
  Fewer trace tasks, sequential ROI trace, and disabling dynamic assignment did not improve aggregate p95.
- Experimental NEON movemask all-empty/all-full fast path:
  `metrics/cm5-fastedge-runs/20260616T220053Z_8743c520649c_e8a9d56543e4_1714d53325a0`.
  Exact, but flag-enabled p95 was worse. The source experiment was reverted.

Next code-level target:

- Reduce emitted run volume before label/hull work, but without gap2's lost detection. The profile says a valid win
  must make fewer or cheaper row intervals, not just optimize union-find. Good candidates are a tag-safe local row-run
  simplifier, a component-aware merge that preserves small-tag separations, or a wider row emitter that produces the
  same gap1/inner-gap semantics with fewer movemask/packing calls.

### 2026-06-16 Late CM5 SIMD/Work-Reduction Pass

Source changes made:

- Boundary supplement gate now computes coverage and density only when the corresponding env gates are enabled.
  Current defaults only enable `FASTEDGE_CURRENT_BOUNDARY_SELECTIVE_MAX_BBOX_AREA`, so this removes scalar
  `quad_bbox_area`/division work from the common path without changing decisions.
- Current boundary component selection now skips per-root ROI intersection scans when the ROI set covers the full
  frame.
- Env helper parsing had already been changed to use `std::env::var_os` to avoid allocating `String`s for env reads.

Fresh CM5 runs:

- Lazy boundary gate only:
  `metrics/cm5-fastedge-runs/20260616T222644Z_8743c520649c_d59f911f4b79_bd3a197a751f`,
  binary `bd3a197a751f`, exact `1362` on 8/8 repeats.
  Aggregate: avg `1.115 ms`, p50 `1.174 ms`, p95 `1.782 ms`.
- Lazy boundary gate plus full-frame ROI skip:
  `metrics/cm5-fastedge-runs/20260616T222808Z_8743c520649c_7d8a95148eda_4601f960fbdf`,
  binary `4601f960fbdf`, exact `1362` on 8/8 repeats.
  Aggregate: avg `1.128 ms`, p50 `1.165 ms`, p95 `1.816 ms`.

Conclusion:

- The lazy boundary gate is a valid exact cleanup, but only a small/noisy speed win.
- The full-frame ROI skip is exact but did not show a stable total p95 improvement in this dataset.
- Direct geometry and span-extrema attempts are still not promotable:
  `metrics/cm5-fastedge-runs/20260616T222326Z_8743c520649c_9b071f3850b3_b9980b9180b4`.
  `FASTEDGE_DIRECT_RELABEL_GEOM=1` kept `1362` but did not materially improve total p95. Span-extrema variants
  dropped to `1322` or `1261`.
- Boundary supplement tightening is not acceptable as a default yet:
  `metrics/cm5-fastedge-runs/20260616T222406Z_8743c520649c_9b071f3850b3_b9980b9180b4`.
  Disabling/tightening the supplement dropped to `1361`; hull max sampled rows `16` dropped to `1355`.
- Candidate-root retention and bbox-row processing did not pan out:
  `metrics/cm5-fastedge-runs/20260616T222848Z_8743c520649c_7d8a95148eda_4601f960fbdf`.
  `TRACE_COMPACT_RETAIN_CANDIDATE_ROOTS=1` and `TRACE_COMPACT_PROCESS_BY_BBOX_ROWS=1` stayed exact but were slower
  or spikier. `TRACE_COMPACT_SKIP_HULL_WHEN_ACTIVE=1` stayed exact and had some low repeats, but stage timings did
  not prove a stable hull reduction, so it was not promoted.

Current measured real target state:

- Best current exact production path is still around avg `1.1 ms`, p50 `1.15-1.20 ms`, p95 `1.75-1.85 ms` on CM5
  local78 with `RAYON_NUM_THREADS=2`.
- Hot costs remain:
  - `emit_trace_cc_runs`: direct row-run emission and labeling, dominated by row-run generation/scanning.
  - `roi_quads`: current hull DP plus boundary extrema.
  - `decode_post`: variant decode over the surviving quads.

Next high-leverage direction:

- Stop treating this as an env-knob problem. The remaining p95 gap needs structural work:
  1. emit fewer equivalent runs from the mask without losing the one-detection-sensitive cases,
  2. fuse per-root candidate evidence into the emit/label pass so hull/boundary/decode can skip more dead roots,
  3. specialize the decode variant path for the common current source so it does less per-quad setup.

### 2026-06-16 CM5 PMU Follow-Up and Trace-ROI Simplification

Source changes made:

- Replaced remaining direct-mask numeric env reads in `fastedge.rs` with the existing `env_usize`, `env_u8`, and
  `env_flag` helpers. This removes avoidable `String` allocation in direct mask setup paths. It is behavior-neutral.
- Changed the live default for `FASTEDGE_DIRECT_TRACE_ROIS` from `1` to `0` after paired CM5 ablation showed no
  detection-set change. This disables an older direct trace-ROI gate while leaving the current compact ROI/hull path
  active.

Deep CM5 PMU baseline:

- Run: `metrics/cm5-pmu-runs/20260616T223121Z_8743c520649c`
- Exact detections: `1362`
- PMU shape: backend stalls dominate; frontend stalls and L1D refills are not the primary problem. This points to
  dependency-heavy scalar row-run/root processing rather than DRAM bandwidth.
- Stage p95 from that run:
  - `mask_prep`: `0.352 ms`
  - `emit_trace_cc_runs`: `0.831 ms`
  - `roi_quads`: `0.460 ms`
  - `append_hull_dp_quads`: `0.275 ms`
  - `append_boundary_extrema_quads`: `0.210 ms`
  - `decode_post`: `0.364 ms`
  - `detect_wall`: `1.834 ms`

Exactness-neutral sweeps rejected:

- Relabel variants:
  `metrics/cm5-fastedge-runs/20260616T223418Z_8743c520649c_299df412a27d_4601f960fbdf`.
  `FASTEDGE_DIRECT_PAR_RELABEL_FAST_BOUNDS=1`, `FASTEDGE_DIRECT_RELABEL_LAZY_BOUNDS=1`, and the combined case all
  kept `1362`, but p95 was equal or worse.
- Current trace representation variants:
  `metrics/cm5-fastedge-runs/20260616T223623Z_8743c520649c_299df412a27d_4601f960fbdf`.
  Bbox-row processing, chain runs, prebuilt extrema, and packed flags did not produce a stable p95 improvement.
- Row-run packing variants:
  `metrics/cm5-fastedge-runs/20260616T223711Z_8743c520649c_299df412a27d_4601f960fbdf` and
  `metrics/cm5-fastedge-runs/20260616T223853Z_8743c520649c_299df412a27d_4601f960fbdf`.
  Gap1 LUT, gap2-inner LUT, fixed gap2-inner, pregrouping, and oct grouping were exact where applicable but did not
  hold a p95 win.
- Inline/post-compact fused runs:
  `metrics/cm5-fastedge-runs/20260616T223938Z_8743c520649c_299df412a27d_4601f960fbdf`.
  Inline fused runs kept `1362` but were slower. Post-compact dropped to `707`, so it is invalid.
- Mask pruning:
  `metrics/cm5-fastedge-runs/20260616T224019Z_8743c520649c_299df412a27d_4601f960fbdf`.
  Increasing exact min-range values did not speed up. Mixed-range/threshold pruning dropped detections without enough
  timing benefit.
- Disabling hull or boundary is not acceptable:
  `metrics/cm5-fastedge-runs/20260616T224316Z_8743c520649c_f124f489ba3c_a839bdae6d27`.
  Boundary off dropped to `1316`; hull off dropped to `1205`.

Promoted/kept results:

- Direct env-read cleanup:
  `metrics/cm5-fastedge-runs/20260616T224235Z_8743c520649c_f124f489ba3c_a839bdae6d27`,
  binary `a839bdae6d27`, exact `1362`.
  Five-repeat aggregate: avg `1.108 ms`, p50 `1.182 ms`, p90 `1.567 ms`, p95 `1.744 ms`, p99 `2.039 ms`, max
  `2.251 ms`.
- `FASTEDGE_DIRECT_TRACE_ROIS=0` paired retest:
  `metrics/cm5-fastedge-runs/20260616T224506Z_8743c520649c_2256b31a60bb_aa09cfeb9b8a`,
  binary `aa09cfeb9b8a`, exact `1362`.
  - Default `0`: avg `1.129 ms`, p50 `1.181 ms`, p90 `1.596 ms`, p95 `1.851 ms`, p99 `2.206 ms`, max `2.615 ms`.
  - Override `1`: avg `1.137 ms`, p50 `1.166 ms`, p90 `1.669 ms`, p95 `1.874 ms`, p99 `2.233 ms`, max `2.684 ms`.

Current conclusion:

- The current real CM5 path remains exact at `1362`, but it is still roughly p95 `1.75-1.9 ms`, depending on run noise.
- The PMU data and internal profiles agree: the dominant issue is scalar row-run/root explosion. Worst frames create
  around `14k` row-runs and over `1.4k` touched roots.
- A sub-1ms path probably requires a new current-candidate path that avoids building/tracing every tiny component:
  either emit component evidence directly while labeling, or produce candidate quads from row-run statistics before
  full hull/boundary/decode work.

### 2026-06-16 CM5 SIMD/Dataflow Follow-Up: Geometry Handoff Defaults

Source changes made:

- Promoted `FASTEDGE_DIRECT_LEAN_CACHE_CELL_MASKS=1`.
- Promoted `FASTEDGE_DIRECT_RELABEL_GEOM=1`.
- Promoted `TRACE_USE_PREBUILT_CURRENT_GEOM=1`.

What this changes:

- The direct mask/run emitter now caches the 16-bit per-cell row masks on the gap2-inner path instead of recomputing
  that mask while emitting runs for each row.
- The root relabel pass now also builds the current-run extrema/hull-row geometry for rooted components.
- The compact trace stage can then consume that prebuilt current geometry instead of rescanning/rebuilding the same
  component geometry later.

Current-head CM5 proof:

- Run: `metrics/cm5-fastedge-runs/20260616T232059Z_8743c520649c_576f1176d366_7c70f76ca089`
- Binary: `7c70f76ca08938d891f9fe390a6d182558802cef081ed87f79b08d5ed76be881`
- Source tree: `576f1176d366`
- Threads: `2`
- Repeats: `5`
- Detections: exact `1362` on every new-default and forced-old-default repeat.

Same-binary paired result:

| case | p95 range | roi p95 range | hull p95 range | boundary p95 range |
|---|---:|---:|---:|---:|
| new default | `1.727-2.010 ms` | `0.391-0.411 ms` | `0.249-0.260 ms` | `0.143-0.160 ms` |
| forced old defaults | `1.703-1.927 ms` | `0.473-0.524 ms` | `0.286-0.306 ms` | `0.210-0.222 ms` |

Interpretation:

- This is a real stage win for `roi_quads`, hull DP, and boundary extrema.
- It is not a total-wall breakthrough because the work is partly moved into `emit_trace_cc_runs`. On hard frames, the
  serial relabel/geometry part of the post-join emitter still costs hundreds of microseconds.
- The path is still worth keeping because it removes duplicate downstream scalar scans and makes the remaining
  bottleneck clearer: post-join root relabel/geometry and decode variants.

Deep profile after the promotion:

- Run: `metrics/cm5-fastedge-runs/20260616T232228Z_8743c520649c_576f1176d366_7c70f76ca089`
- Binary: `7c70f76ca08938d891f9fe390a6d182558802cef081ed87f79b08d5ed76be881`
- Exact detections: `1362`
- Worst 1280-wide frames show two-band direct emission around `0.7-1.1 ms`, then serial relabel/geometry around
  `0.3-0.7 ms`. Trace-current then spends most of its time in hull collection, roughly `0.15-0.28 ms` on the hardest
  frames.

Rejected or inconclusive in this follow-up:

- Prebuilt current chains:
  `metrics/cm5-fastedge-runs/20260616T232319Z_8743c520649c_576f1176d366_7c70f76ca089`.
  Exact `1362`, but p95 was worse than current geometry because chain building plus candidate-root walking paid back
  the emitter savings.
- Prebuilt extrema-only:
  same run, exact `1362`, but p95 was worse than current geometry.
- No prebuilt geometry:
  same run, exact `1362`, but ROI/hull/boundary stages returned to the slower old shape.
- Decode/variant caps:
  `metrics/cm5-fastedge-runs/20260616T232357Z_8743c520649c_576f1176d366_7c70f76ca089`.
  `FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=4/6`, disabling supplemental, and lowering supplemental variants all lost
  detections (`1354-1361`), so none are valid for the current quality target.
- `RUSTFLAGS='-C target-cpu=cortex-a76'`:
  `metrics/cm5-fastedge-runs/20260616T232521Z_8743c520649c_576f1176d366_e2a1f7766958`.
  Exact `1362`, but p95 overlapped the generic build noise (`1.737-1.926 ms`). It is not promoted yet. If we keep
  testing tuned builds, the harness needs to record `RUSTFLAGS` in provenance.

SIMD read:

- NEON is already used in the mask/cell-stat and 16-pixel compare paths.
- The remaining p95 cost is not primarily "missing NEON"; it is the scalar work created by NEON output: 16-bit mask
  extraction, row-run emission, root relabeling, scattered per-root geometry updates, hull span collection, and decode
  variant generation.
- Bigger wins need dataflow changes that make those scalar stages do less work:
  1. candidate-aware relabel/geometry so we do not build hull geometry for roots that never survive ROI gating,
  2. a packed run/root representation that reduces `CcRun` traffic and root array writes,
  3. a cheaper exact decode pregate that removes variant work without losing the current supplemental-carried tags.

### 2026-06-16 Late CM5 Perf Iteration: Current Bottleneck Recheck

Source/test infrastructure changes kept:

- `scripts/cm5-fastedge-run.sh` now records `RUSTFLAGS` and `CARGO_ENCODED_RUSTFLAGS` in `build.log`,
  `run_info.txt`, `binary_info.txt`, `provenance.json`, `MANIFEST.txt`, and `rerun.sh`. This closes the tuned-vs-generic
  build provenance gap from the A76 codegen test.

Fresh current-head proof after reverting an unsuccessful geometry-area gate:

- Run: `metrics/cm5-fastedge-runs/20260616T233558Z_8743c520649c_b0cb2f35b412_7c70f76ca089`
- Binary: `7c70f76ca08938d891f9fe390a6d182558802cef081ed87f79b08d5ed76be881`
- Threads: `2`
- Detections: exact `1362` for all three repeats.
- Wall p95: `1.775-1.877 ms`
- Main stage p95 ranges:
  - `mask_prep`: `0.294-0.421 ms`
  - `emit_trace_cc_runs`: still the dominant hidden cost, around `0.89-1.05 ms` in neighboring current runs
  - `roi_quads`: `0.406-0.411 ms`
  - `append_hull_dp_quads`: `0.254-0.264 ms`
  - `append_boundary_extrema_quads`: `0.155-0.159 ms`
  - `decode_post`: `0.349-0.355 ms`

Deep PMU/current profile:

- Run: `metrics/cm5-pmu-runs/20260616T232843Z_8743c520649c`
- Exact detections: `1362`
- PMU shape:
  - backend stalls remain high (`~401M` scaled)
  - frontend stalls are low (`~23.8M` scaled)
  - branch miss is tiny (`~3.0M` scaled over `~1.77B` predicted branches)
  - L1/L2 refill is not the primary signature
- Interpretation is unchanged: the hot work is backend/data-dependency heavy scalar movement, not branch prediction or
  raw DRAM bandwidth.

Internal profile read:

- The suite still creates heavy row-run/root workloads:
  - `cc_run_count` p95 about `9730`, max `14550`
  - `trace_touched_root_count` p95 about `621`, max `1451`
  - `trace_roi_frame_coverage_x10000` is `10000`, so this path is effectively full-frame coverage; spatial ROI is not
    pruning the current hard frames.
- Join profile showed the worst frames spending hundreds of microseconds in serial post-join relabel/geometry:
  - worst observed join/relabel profile totals around `1.2-1.75 ms`
  - relabel/geometry alone reached roughly `0.54-0.71 ms` on the hardest rows

Rejected in this iteration:

- Geometry area gate inside relabel:
  `metrics/cm5-fastedge-runs/20260616T233231Z_8743c520649c_b14c7b37899a_695f25a528cb`.
  It stayed exact but did not improve p95 and was reverted.
- Candidate-root retention/build after gating:
  `metrics/cm5-fastedge-runs/20260616T233004Z_8743c520649c_b0cb2f35b412_7c70f76ca089`.
  Exact, but not a stable p95 win.
- Parallel-bounds/no-geometry variants:
  `metrics/cm5-fastedge-runs/20260616T233402Z_8743c520649c_b0cb2f35b412_695f25a528cb`.
  Exact, but slower because ROI/hull/boundary stages regress when prebuilt current geometry is disabled.
- Emitter grouping/cache sweeps after the rejected geometry-area build are not authoritative for current-head timing
  because they reused that binary with `--no-build`. They should not be used as current proof.

Next implementation target:

- Stop looking for more env-only wins. The next plausible code-level jump is a real parallel relabel+geometry handoff:
  build per-band rooted bounds/extrema/hull-row spans in separate scratch storage, then merge per-root geometry after the
  split boundary merge. That attacks the `0.3-0.7 ms` serial post-join section without giving up the faster downstream
  prebuilt-geometry trace path.

### 2026-06-16 CM5 SIMD/Decode Trim Round

Source changes made:

- Added an env-gated candidate-root side list (`TRACE_COMPACT_BUILD_CANDIDATE_ROOTS`) in the current labeled trace
  path. It stays off by default. It remained exact, but the p95 gain was not stable enough to promote.
- Added `FASTEDGE_LIVE_PRIMARY_SKIP_CENTER_PX` and promoted the live default to `8`. This skips primary variant
  generation around centers that already decoded. `16` and `32` introduced one extra detection, so `8` is the current
  conservative cap.
- Tightened supplemental decode defaults from `80` variants / `8` attempts per source to `72` variants / `6` attempts
  per source. This stayed exact in the paired CM5 sweeps and trims duplicate supplemental work.

CM5 validation:

- Final current-head run:
  `metrics/cm5-fastedge-runs/20260616T230802Z_8743c520649c_3d7890d74a9d_19d693e2ab82`,
  binary `19d693e2ab82`, exact `1362`.
- Five-repeat aggregate for current defaults:
  avg `1.105 ms`, p50 `1.132 ms`, p90 `1.586 ms`, p95 `1.828 ms`, p99 `2.152 ms`, max `2.840 ms`.
- Same binary, old decode caps (`primary_skip=1`, supplemental `80/8`):
  avg `1.107 ms`, p50 `1.163 ms`, p90 `1.565 ms`, p95 `1.833 ms`, p99 `2.154 ms`, max `3.037 ms`.
- Stage p95 average for current defaults:
  `mask_prep 0.357 ms`, `roi_quads 0.484 ms`, `append_hull_dp_quads 0.304 ms`,
  `append_boundary_extrema_quads 0.211 ms`, `decode_post 0.345 ms`, `post 0.058 ms`.

Rejected/retested ideas from this round:

- Existing row-emitter flags (`gap1_lut`, `oct_pending`, `pregroup`, `cache_masks`, `fixed_gap2`, `gap2_outer`,
  fused labeled bounds, parallel bounds) did not produce a stable exact win. `gap2_outer` dropped a detection.
- `TRACE_COMPACT_SKIP_HULL_WHEN_ACTIVE=1` with the 24k area cap stayed exact but averaged neutral on current head.
- Cell-stat alternates (`FASTEDGE_PAR_CELL16`, approximated cell means, pair-only stats) stayed exact where tested,
  but did not beat the current hot4 NEON cell-stat path over the longer validation.
- Supplemental attempts/output cap `4` dropped three detections, so it is invalid for the current quality target.

Updated bottleneck read:

- The remaining gap is not from missing NEON in the pixel compare or cell-stat pass; those are already vectorized.
- The expensive work is the scalar shape of the pipeline after vectorization: row-run emission, root labeling, root
  filtering, hull span collection, and decode variants over many candidate quads.
- Next serious speed path is structural: produce fewer row-runs/roots for the same evidence, or fuse candidate
  acceptance deeper into labeling so hull/boundary/decode never sees dead roots.

### 2026-06-17 CM5 SIMD/Data-Movement Follow-Up

Current proof baseline remains:

- `metrics/cm5-fastedge-runs/20260617T000453Z_8743c520649c_b0cb2f35b412_7c70f76ca089`
- binary `7c70f76ca08938d891f9fe390a6d182558802cef081ed87f79b08d5ed76be881`
- exact `1362` detections
- p95 repeats: `1.773 / 1.911 / 1.850 ms`

Deep profile read:

- `metrics/cm5-fastedge-runs/20260617T001656Z_8743c520649c_b0cb2f35b412_7c70f76ca089`
- `FASTEDGE_DIRECT_LEAN_PROFILE=1 FASTEDGE_DIRECT_EMIT_PROFILE=1 FASTEDGE_DIRECT_LABEL_PROFILE=1`
- exact `1362`.
- Emitter profile over all split bands:
  - active cells avg `786.958`, p95 `1372`, max `1530`
  - partial cells avg `712.319`, p95 `1309`, max `1485`
  - emitted row-runs avg `3777.806`, p95 `6846`, max `9370`
  - select avg `24.660 us`, p95 `34.628 us`
  - emit avg `152.047 us`, p95 `293.607 us`, max `342.871 us`
  - label avg `59.068 us`, p95 `90.202 us`, max `138.296 us`
- The current hot path is definitely the cached-mask emitter path:
  - dispatch cached masks total `820592`
  - row-run total `272002`
  - zero masks `248232`, full masks `188474`, mixed masks `383886`
- Interpretation: the pixel compare itself is already NEON-friendly. The remaining cost is turning many 16-bit row
  masks into variable-length runs and then relabeling those runs.

Retested/rejected:

- `FASTEDGE_DIRECT_DEFER_BOTTOM_LABEL_OFFSET=0`:
  `metrics/cm5-fastedge-runs/20260617T001202Z_8743c520649c_b0cb2f35b412_7c70f76ca089`
  stayed exact, but it is not a real lever under current geometry defaults. Five-repeat p95 mean was `1.815 ms`
  versus current `1.852 ms`, with overlapping noise and worse p99/max.
- Primary variant disable/caps:
  `metrics/cm5-fastedge-runs/20260617T001402Z_8743c520649c_b0cb2f35b412_7c70f76ca089`.
  Disabling primary variants dropped six semantic detections: `j4:5`, `c5:5`, `g5-cap001:15`, `g5-cap009:15`,
  `cap012:28`, `cap014:15`. Primary cap `4` still missed `c5:5`, `g5-cap001:15`, `cap012:28`; cap `2`
  additionally missed `g5-cap009:15`.
- `FASTEDGE_LIVE_PRIMARY_SKIP_CENTER_PX=12`:
  `metrics/cm5-fastedge-runs/20260617T001541Z_8743c520649c_b0cb2f35b412_7c70f76ca089`
  stayed exact but did not reduce `build_primary_variants`; apparent total timing improvement was mostly mask noise.
- Cache-mode toggles:
  `metrics/cm5-fastedge-runs/20260617T001804Z_8743c520649c_b0cb2f35b412_7c70f76ca089`.
  `no_cache`, `pair_no_cache`, and `quad_no_cache` all stayed exact, but none produced a stable emit-stage win.
- Cached-mask zero-fill edit:
  `metrics/cm5-fastedge-runs/20260617T002031Z_8743c520649c_7cc83e469625_73fffeaf68fc`,
  binary `73fffeaf68fc`.
  The code avoided clearing/resizing `cached_cell_masks` every band and provided
  `FASTEDGE_DIRECT_CLEAR_CACHED_MASKS=1` to restore old behavior. It stayed exact, but default no-zero-fill was
  worse in the same rebuilt binary: p95 mean `1.880 ms` versus old clear behavior `1.781 ms`. The edit was reverted.

Next viable code-level directions:

- Do not spend more time on cache on/off or primary cap env sweeps without a new selection signal.
- The highest-value route is reducing row-run count or making row-run emission coarser before labeling. The profile
  shows many row masks are zero/full and the total emitted run volume is the real driver.
- A larger but plausible structural path is a compact/SoA row-run representation for the direct current path, or a
  fused geometry builder that avoids storing and rescanning full `CcRun { usize, usize, usize, usize }` records.

### 2026-06-17 CM5 Follow-Up Attempts

Fresh current-source proof/reject runs:

- Isolated sparse cached row filter:
  `metrics/cm5-fastedge-runs/20260617T013114Z_8743c520649c_2cd86612cdf2_b753bf98d72f`,
  binary `b753bf98d72f`.
  `iso2`, `iso4`, and `iso8` all stayed exact at `1362`, but did not improve timing. The filter only reduced
  `cc_run_count` p95 from about `9730` to `9600-9650` and did not reduce candidate quads, so the extra per-row work
  outweighed the tiny run-volume drop. Rejected and removed.
- Cached-mask LUT expansion:
  `metrics/cm5-fastedge-runs/20260617T013315Z_8743c520649c_99c88bb14e97_248fe40cc184`,
  binary `248fe40cc184`.
  Exact at `1362`, but neutral/slower versus current. Rejected and removed.
- Decode/variant caps:
  `metrics/cm5-fastedge-runs/20260617T013411Z_8743c520649c_99c88bb14e97_248fe40cc184`.
  Primary caps, supplemental disable, and supplemental caps all lost detections. Supplemental source pregate stayed
  exact but slowed decode. Rejected.
- Emitter implementation toggles:
  `metrics/cm5-fastedge-runs/20260617T013440Z_8743c520649c_99c88bb14e97_248fe40cc184`.
  `no_cache_masks`, `pregroup`, `quad_pending`, `oct_pending`, and `label_buffers` stayed exact in the short pass;
  `gap2_lut` was worse. `no_cache_masks` looked promising in the short pass but needed a longer proof.
- Cache-off longer proof:
  `metrics/cm5-fastedge-runs/20260617T013905Z_8743c520649c_6096acb3a404_8fee0f219aed`,
  binary `8fee0f219aed`.
  Fresh rebuilt source with default cache-off compared to explicit old cache-on:
  - default cache-off: exact `1362`, avg `1.1186 ms`, p95 mean `1.8505 ms`, max `4.0994 ms`
  - old cache-on: exact `1362`, avg `1.0971 ms`, p95 mean `1.8302 ms`, max `4.0667 ms`
  Cache-off is not a stable win. Default restored to cache-on.
- Active hull pregate:
  `metrics/cm5-fastedge-runs/20260617T013905Z_8743c520649c_6096acb3a404_8fee0f219aed`.
  `TRACE_COMPACT_SKIP_HULL_ACTIVE_PREGATE=1` with delta/range `4/6` stayed exact but was worse overall:
  p95 mean `1.9656 ms`. Rejected.
- Boundary/hull toggles:
  `metrics/cm5-fastedge-runs/20260617T013732Z_8743c520649c_99c88bb14e97_248fe40cc184`.
  Disabling current boundary extrema stayed exact but shifted cost elsewhere and was slower. Disabling component
  boundary extrema dropped to `1316` detections. Disabling hull dropped to `1295` and exploded ROI/trace cost.
  Rejected.
- Cortex-A76 codegen:
  `metrics/cm5-fastedge-runs/20260617T014059Z_8743c520649c_863e78d5f6aa_5932fcc318c1`,
  binary `5932fcc318c1`, built with `RUSTFLAGS='-C target-cpu=cortex-a76'`.
  Exact `1362`, but no stable win: avg `1.1039 ms`, p95 mean `1.8648 ms`, max `5.4928 ms`.

Current conclusion:

- No code/config change from this round should be promoted.
- The CM5 bottleneck remains structural, not a simple env/codegen knob:
  row-run emission/labeling volume, hull/boundary work over too many roots, and variant decode over too many candidate
  quads.
- Realistic next attempts need to change representation or work admission:
  compact/SoA `CcRun`, fused label-to-hull geometry so we stop storing/rescanning runs, or a stronger root admission
  score before hull/boundary/decode.

### 2026-06-17 Inline Fused Run Default

Kept change:

- `FASTEDGE_DIRECT_INLINE_FUSED_RUNS=1`
- `TRACE_USE_POST_COMPACT_RUNS=1`
- `FASTEDGE_DIRECT_POST_COMPACT` remains off. The post-compact detector path is invalid for current quality because
  it dropped to `707` detections in the short sweep.

Evidence:

- Short sweep:
  `metrics/cm5-fastedge-runs/20260617T171233Z_8743c520649c_863e78d5f6aa_5932fcc318c1`,
  binary `5932fcc318c1`.
  `inline_fused` stayed exact at `1362`; `post_compact` and `post_inline` dropped to `707`.
- Longer pre-default proof:
  `metrics/cm5-fastedge-runs/20260617T171304Z_8743c520649c_863e78d5f6aa_5932fcc318c1`.
  Exact `1362` for both cases across 6 repeats:
  - current: avg `1.0967 ms`, p95 mean `1.8357 ms`, max `3.7723 ms`
  - inline fused: avg `1.0861 ms`, p95 mean `1.7364 ms`, max `4.1119 ms`
- Fresh source proof after enabling defaults:
  `metrics/cm5-fastedge-runs/20260617T171526Z_8743c520649c_e5060b8db049_e00917a91244`,
  binary `e00917a91244`.
  Exact `1362` for both cases across 10 repeats:
  - default inline fused: avg `1.1092 ms`, p95 mean `1.8320 ms`, p99 mean `2.3819 ms`, max `5.2897 ms`
  - inline off: avg `1.1154 ms`, p95 mean `1.9213 ms`, p99 mean `2.6741 ms`, max `8.0071 ms`

Stage movement in the 10-repeat proof:

- `emit_trace_cc_runs` p95 improved from `1.0259 ms` to `0.9577 ms`.
- `detect_wall` p95 improved by about `0.089 ms`.
- `decode_post` was unchanged at about `0.236 ms` avg / `0.37 ms` p95, so this was not a decode-quality shortcut.

Interpretation:

- This is a small but real structural win. It uses the existing inline fused run representation so trace can consume
  the relabeled run stream more directly, rather than relying only on the older current-run path.
- The next target remains the same larger bottleneck: reduce or compress the `CcRun` stream itself, because we still
  spend about `0.49 ms` avg / `0.96 ms` p95 in `emit_trace_cc_runs`.

### 2026-06-17 Relabel And Fused-Run Follow-Up

Rejected attempts:

- Specialized inline-fused relabel loop:
  `metrics/cm5-fastedge-runs/20260617T172934Z_8743c520649c_ce04eb49bf5d_0b2b5965a274`,
  binary `0b2b5965a274`.
  Exact `1362` for both cases across 10 repeats, but no stable timing win:
  - specialized on: avg `1.1160 ms`, p95 mean `1.8521 ms`, max mean `2.8882 ms`
  - specialized off: avg `1.0900 ms`, p95 mean `1.8489 ms`, max mean `2.7872 ms`
  Rejected and removed.
- Parallel inline-fused relabel:
  `metrics/cm5-fastedge-runs/20260617T172521Z_8743c520649c_4ec9c61e02f3_0f66ddc63954`.
  Exact `1362`, but slower: the relabel work is too small and merge-heavy for a second Rayon split here.
  Rejected and removed.
- Compact `FusedRun` label from `u32` to `u16`:
  `metrics/cm5-fastedge-runs/20260617T172814Z_8743c520649c_ee4ebc8633dd_0a7d02b58467`.
  Exact `1362`, but p95 was not better. The fused-run stream's label width is not the limiting memory pressure.
  Rejected and removed.

Conclusion:

- The relabel loop shape and fused-run item size are not the current lever.
- The remaining realistic speed path is earlier work reduction: fewer runs/roots/quads entering hull, boundary, and
  decode, or a more structural `CcRun`/bounds representation that avoids writing and then rereading the same run data.

### 2026-06-17 Current-Head Split, Variant, PMU, And Geometry Follow-Up

Current-head proof after removing rejected relabel/layout experiments:

- `metrics/cm5-fastedge-runs/20260617T173207Z_8743c520649c_e5060b8db049_e00917a91244`,
  binary `e00917a91244`.
- Exact `1362` detections across 6 repeats.
- Mean timing: avg `1.1141 ms`, p50 `1.1405 ms`, p90 `1.6691 ms`, p95 `1.8604 ms`,
  p99 `2.4062 ms`, max `3.1021 ms`.

Deep current profile:

- `metrics/cm5-fastedge-runs/20260617T173255Z_8743c520649c_e5060b8db049_e00917a91244`.
- Exact `1362`; profiling overhead makes wall p95 higher.
- Stage p95 under profiling:
  - `mask_prep`: `0.3135 ms`
  - `emit_trace_cc_runs`: `1.3689 ms`
  - `roi_quads`: `0.4341 ms`
  - `append_hull_dp_quads`: `0.2794 ms`
  - `append_boundary_extrema_quads`: `0.1600 ms`
  - `decode_post`: `0.3566 ms`
- Work stats: `cc_run_count` p95 `9730`, max `14550`; `trace_touched_root_count` p95 `621`,
  max `1451`; `candidate_quads_total` p95 `112`, max `139`.

Current PMU:

- `metrics/cm5-pmu-runs/20260617T173835Z_8743c520649c`, binary `e00917a91244`.
- Exact `1362`.
- Counter shape:
  - IPC `2.349`
  - branch miss rate `0.171%`
  - L1D refill rate `0.888%`
  - L2D refill rate `9.086%`
  - last-level read miss rate `59.215%`
  - frontend stalls `1.108%` of cycles
  - backend stalls `18.514%` of cycles
- Interpretation is unchanged: this is not branch-predictor limited and not frontend limited. The largest remaining
  cost is backend/data-pressure from row-run/root/candidate work.

Rejected current-head sweeps:

- Split policy:
  `metrics/cm5-fastedge-runs/20260617T173429Z_8743c520649c_e5060b8db049_e00917a91244` and longer A/B
  `metrics/cm5-fastedge-runs/20260617T173527Z_8743c520649c_e5060b8db049_e00917a91244`.
  `FASTEDGE_DIRECT_SPLIT_DEN=8 FASTEDGE_DIRECT_SPLIT_NUM=5` stayed exact and slightly improved p99/max, but p95 was
  effectively neutral in the longer A/B (`1.8295 ms` vs current `1.8303 ms`). Not promoted.
- Variant caps/gates:
  `metrics/cm5-fastedge-runs/20260617T173633Z_8743c520649c_e5060b8db049_e00917a91244` and longer A/B
  `metrics/cm5-fastedge-runs/20260617T173730Z_8743c520649c_e5060b8db049_e00917a91244`.
  Real caps lost detections (`1356`-`1361`). `FASTEDGE_LIVE_SUPPLEMENTAL_VARIANT_PREGATE_MIN_TOTAL=28` stayed exact
  and lowered decode p95 slightly, but total p95 was worse in the longer A/B (`1.9187 ms` vs current `1.8888 ms`).
  Not promoted.
- Disable relabel geometry:
  `metrics/cm5-fastedge-runs/20260617T173934Z_8743c520649c_e5060b8db049_e00917a91244`.
  Exact `1362`, but it shifts cost into ROI/hull/boundary because later stages lose prebuilt geometry:
  `roi_quads` p95 mean rises from `0.424 ms` to `0.517 ms`, hull from `0.268 ms` to `0.338 ms`, boundary from
  `0.146 ms` to `0.213 ms`. Not promoted.

Next direction:

- Stop looking for simple env/cap wins unless there is a new selection signal.
- The most realistic code-level path is structural: reduce the `CcRun` stream or stop rereading it. Current `CcRun`
  is four `usize`s, so hard frames move tens to hundreds of kilobytes of run/root data through multiple dependent
  passes. A serious attempt should either compact run storage for the hot direct path or build enough root geometry
  during emission to avoid later full run relabel/scan work.

### 2026-06-17 Relabel Geometry Specialization

Change:

- Added `FASTEDGE_DIRECT_RELABEL_GEOM_SPECIALIZED`.
- Promoted it in live defaults after CM5 proof.
- This is not a detector shortcut or fallback. It is the same relabel-bounds + prebuilt-geometry path, but the hot
  relabel loop now has a specialized implementation for the live case:
  - relabel run root
  - update root bbox/pixel counts
  - update extrema points
  - append/merge root hull row spans
  in one loop without the generic per-run `relabel_geom`/`relabel_extrema` dispatch and without the generic geometry
  helper's extra guard/helper call.

CM5 A/B with explicit env flag:

- Run: `metrics/cm5-fastedge-runs/20260617T174430Z_8743c520649c_e8f376ea4622_758c17e63420`, binary
  `758c17e63420`.
- Exact `1362` detections for both current and specialized across 6 repeats.
- Mean p95: current `1.8605 ms`, specialized `1.8158 ms`.
- Mean p99: current `2.3442 ms`, specialized `2.3284 ms`.
- Mean max: current `2.7638 ms`, specialized `2.5795 ms`.

Same-binary profile A/B:

- Run: `metrics/cm5-fastedge-runs/20260617T174602Z_8743c520649c_e8f376ea4622_758c17e63420`, binary
  `758c17e63420`.
- Exact `1362` detections for both cases.
- Join/relabel bucket:
  - current relabel `250.5 us avg`, `496.9 us p95`, `715.7 us max`
  - specialized relabel `224.3 us avg`, `372.2 us p95`, `567.3 us max`
- Trace-current total also moved slightly down under profile: `272.1 us p95` to `261.0 us p95`.
- Total profile timing still has device noise spikes, so the result is a small structural win, not a broad solution.

Longer non-profile A/B:

- Run: `metrics/cm5-fastedge-runs/20260617T174630Z_8743c520649c_e8f376ea4622_758c17e63420`, binary
  `758c17e63420`.
- Exact `1362` detections for both current and specialized across 12 repeats.
- Mean p95: current `1.8423 ms`, specialized `1.8059 ms`.
- Mean p99: current `2.4703 ms`, specialized `2.3698 ms`.
- Mean max: current `3.1009 ms`, specialized `2.9647 ms`.

Rebuilt default proof after promoting the flag:

- Run: `metrics/cm5-fastedge-runs/20260617T174758Z_8743c520649c_8e504c18c1c2_370f9ffaf832`, binary
  `370f9ffaf832`.
- Exact `1362` detections across 6 repeats.
- Mean timing:
  - avg `1.0887 ms`
  - p50 `1.1402 ms`
  - p90 `1.5532 ms`
  - p95 `1.7511 ms`
  - p99 `2.2755 ms`
  - max `2.8563 ms`
- Stage p95 means:
  - mask `0.2998 ms`
  - roi `0.4125 ms`
  - hull `0.2603 ms`
  - boundary `0.1518 ms`
  - decode `0.3528 ms`
  - post `0.0591 ms`

Remaining bottleneck:

- The specialization confirms the relabel loop had removable overhead, but the bigger cost is still the row-run/root
  stream itself. Hard frames still emit roughly `7.6k` average runs and up to `14.6k` runs, and that data is touched
  repeatedly as `CcRun { y, x0, x1, label }` using `usize` fields.
- Next realistic speed work should target data movement:
  - compact hot-path run storage,
  - build more root geometry during row emission,
  - or reduce run count before relabel without changing mask semantics.

### 2026-06-17 Unchecked Relabel Geometry Hot Loop

Change:

- Added `FASTEDGE_DIRECT_RELABEL_GEOM_UNCHECKED`.
- Promoted it in live defaults after CM5 A/B and rebuilt-default proof.
- This is the same detector behavior as the specialized relabel-geometry path above. It removes repeated release-mode
  slice bounds checks in the hot root relabel / bbox / extrema / hull-span loop. The assumptions are asserted in debug:
  - compressed `run.label + label_offset` indexes `parent`
  - resolved `root` indexes all root arrays
  - emitted runs have `x0 < x1` and `y < frame_height`
- No fallback, rescue path, image-specific rule, or detection shortcut was added.

CM5 A/B, explicit env flag:

- Run: `metrics/cm5-fastedge-runs/20260617T175136Z_8743c520649c_00602157cfdd_2075d7c33de7`, binary
  `2075d7c33de7`.
- Exact `1362` detections for both current and unchecked across 6 repeats.
- Mean p95: current `1.7938 ms`, unchecked `1.7575 ms`.
- Mean p99: current `2.6201 ms`, unchecked `2.3125 ms`.
- Mean max: current `3.4504 ms`, unchecked `2.8049 ms`.

Deep profile A/B:

- Run: `metrics/cm5-fastedge-runs/20260617T175213Z_8743c520649c_00602157cfdd_2075d7c33de7`, binary
  `2075d7c33de7`.
- Exact `1362` detections for both cases.
- Join/relabel bucket:
  - current relabel `241.7 us avg`, `422.6 us p95`, `676.1 us max`
  - unchecked relabel `195.3 us avg`, `323.8 us p95`, `540.3 us max`
- Join total:
  - current `768.3 us avg`, `1313.1 us p95`, `1542.9 us max`
  - unchecked `723.3 us avg`, `1095.7 us p95`, `1431.3 us max`
- The profile confirms this is reducing the intended CPU work. It does not fix the larger row-run stream cost.

Longer non-profile A/B:

- Run: `metrics/cm5-fastedge-runs/20260617T175239Z_8743c520649c_00602157cfdd_2075d7c33de7`, binary
  `2075d7c33de7`.
- Exact `1362` detections for both current and unchecked across 12 repeats.
- Mean p95: current `1.7792 ms`, unchecked `1.7261 ms`.
- Mean p99: current `2.4407 ms`, unchecked `2.2273 ms`.
- Mean max: current `3.2306 ms`, unchecked `2.7006 ms`.

Rebuilt default proof after promoting the flag:

- Run: `metrics/cm5-fastedge-runs/20260617T175414Z_8743c520649c_7bbed7162191_48cf29912424`, binary
  `48cf29912424`.
- Exact `1362` detections across 6 repeats.
- Mean timing:
  - avg `1.0688 ms`
  - p50 `1.1102 ms`
  - p90 `1.4879 ms`
  - p95 `1.7696 ms`
  - p99 `2.3716 ms`
  - max `2.7785 ms`
- Stage p95 means:
  - mask `0.2999 ms`
  - roi `0.4110 ms`
  - hull `0.2602 ms`
  - boundary `0.1467 ms`
  - decode `0.3604 ms`
  - post `0.0563 ms`

Updated interpretation:

- We removed another chunk of overhead from relabel geometry, but p95 is still dominated by the same structural issue:
  high run counts and root-array traffic. The next meaningful attempt should avoid creating/moving so many wide
  `CcRun`s or carry compact root geometry directly out of row-run emission.

Rejected follow-up: defer bottom label offset for relabel geometry:

- Experiment: allow the two-band path to skip pre-adding `top_label_len` into every bottom-band run label, then relabel
  top and bottom slices separately with `label_offset`.
- Run: `metrics/cm5-fastedge-runs/20260617T175812Z_8743c520649c_0a74f77bacae_5ca7558180df`, binary
  `5ca7558180df`.
  Exact `1362`, short p95 looked better (`1.7476 ms` current, `1.6656 ms` defer), but p99/max were not better.
- Deep profile:
  `metrics/cm5-fastedge-runs/20260617T175846Z_8743c520649c_0a74f77bacae_5ca7558180df`.
  Relabel p95 worsened (`316.5 us` current, `461.1 us` defer); append did not materially improve.
- Longer A/B:
  `metrics/cm5-fastedge-runs/20260617T175917Z_8743c520649c_0a74f77bacae_5ca7558180df`.
  Exact `1362`, but p95 worsened (`1.7314 ms` current, `1.7704 ms` defer), p99 worsened (`2.2099 ms`,
  `2.2658 ms`), and max worsened (`2.6428 ms`, `2.7426 ms`).
- Result: removed. The extra split relabel work costs more than the saved bottom-label mutation pass.

## 2026-06-17 Post-Relabel Speed Probes

Current profile target:

- Fresh profiled run: `metrics/cm5-fastedge-runs/20260617T180702Z_8743c520649c_7bbed7162191_48cf29912424`.
- Exact `1362` detections.
- Profile instrumentation raises wall time, so use this for relative cost only.
- Emit profile across the 78-image suite:
  - active cells avg `787.0`, p95 `1417.5`, max `1530`
  - partial cells avg `712.3`, p95 `1338.2`, max `1485`
  - cached masks sum `820592`, mixed masks sum `383886`
  - row runs avg `3777.8`, p95 `6850.1`, max `9370`
- Join profile:
  - per-band select avg `24.9 us`, emit avg `162.8 us`, label avg `58.0 us`
  - join total avg `764.8 us`, p95 `1326.5 us`
  - join emit/wait bucket p95 `835.9 us`
  - relabel p95 `319.6 us`
- Interpretation: the next real speedup has to reduce row-run/root work or replace the relabel/geometry data flow.
  Bitmask micro-tweaks alone are too small.

Rejected probes:

- `FASTEDGE_DIRECT_CACHE_MASK_UNINIT=1`
  - Code experiment: avoid zero-filling cached mask slots that full cells never read.
  - Run: `metrics/cm5-fastedge-runs/20260617T180450Z_8743c520649c_cc563035e77f_4502e10a1834`.
  - Exact `1362`, but mean p95 worsened (`1.7394 ms` current, `1.7772 ms` uninit) and max worsened.
  - Result: removed from code.
- `FASTEDGE_DIRECT_LEAN_GAP1_LUT=1`
  - Run: `metrics/cm5-fastedge-runs/20260617T180602Z_8743c520649c_7bbed7162191_4502e10a1834`.
  - Exact `1362`, but mean p95 worsened (`1.7908 ms` current, `1.8203 ms` LUT).
  - Result: not promoted.
- Remove candidate families:
  - Run: `metrics/cm5-fastedge-runs/20260617T180800Z_8743c520649c_7bbed7162191_48cf29912424`.
  - Disabling boundary extrema dropped to `1316` detections.
  - Disabling hull DP dropped to `1261` detections.
  - Disabling both produced `0` detections.
  - Result: not viable without a replacement source.
- Live variant ownership:
  - Run: `metrics/cm5-fastedge-runs/20260617T180947Z_8743c520649c_7bbed7162191_48cf29912424`.
  - Disabling primary variants dropped to `1356` detections.
  - Disabling supplemental variants dropped to `1359` detections.
  - Disabling lattice rescue dropped to `1345` detections.
  - Result: these paths are carrying detections; trimming them needs a replacement, not a blind delete.
- Split/band shape:
  - Short split test: `metrics/cm5-fastedge-runs/20260617T181039Z_8743c520649c_7bbed7162191_48cf29912424`.
  - Long split1 test: `metrics/cm5-fastedge-runs/20260617T181101Z_8743c520649c_7bbed7162191_48cf29912424`.
  - `FASTEDGE_DIRECT_SPLIT_BANDS=1` kept `1362` detections but long-run mean p95 worsened (`1.7074 ms`
    current, `1.7572 ms` split1).
  - `FASTEDGE_DIRECT_SPLIT_BANDS=4` was slower; `8` bands dropped to `655` detections.
  - Auto/custom split did not produce a clean win:
    `metrics/cm5-fastedge-runs/20260617T181150Z_8743c520649c_7bbed7162191_48cf29912424`.
- Build bounds during labeling:
  - Run: `metrics/cm5-fastedge-runs/20260617T181214Z_8743c520649c_7bbed7162191_48cf29912424`.
  - `FASTEDGE_DIRECT_LEAN_BOUNDS=1` dropped to `1263` detections and was slower.
  - `FASTEDGE_DIRECT_RELABEL_BOUNDS=0` kept `1362` but was slower overall.
  - Result: current relabel geometry remains the better path.
- Cached mask off / grouped direct emission:
  - Short run: `metrics/cm5-fastedge-runs/20260617T181242Z_8743c520649c_7bbed7162191_48cf29912424`.
  - Long run: `metrics/cm5-fastedge-runs/20260617T181306Z_8743c520649c_7bbed7162191_48cf29912424`.
  - `FASTEDGE_DIRECT_LEAN_CACHE_CELL_MASKS=0` kept `1362`, but long-run mean p95 worsened (`1.7043 ms`
    current, `1.7373 ms` no-cache).
  - Pregroup/fixed/lut variants were not stable wins.
- Cortex-A76 codegen:
  - Run: `metrics/cm5-fastedge-runs/20260617T181428Z_8743c520649c_7bbed7162191_337fcef63dff`.
  - Built with `RUSTFLAGS='-C target-cpu=cortex-a76'`.
  - Exact `1362`, but p95 mean `1.7849 ms`; not better than recent generic current runs.

Next plausible code-level targets:

- Replace the `CcRun { y, x0, x1, label }` stream with a narrower packed run format for the direct live path.
  Current runs fit in `u16/u16/u16/u32`; the existing `usize` fields waste bandwidth on CM5.
- Fuse row-run emission and geometry accumulation enough to avoid relabeling every run for hull/extrema data.
- Add a live-only candidate/source accounting pass so variants/lattice decode only run for frames where their source
  actually owns a needed detection class.
- Reduce primary/supplemental variant construction by generating only from candidate classes that historically own the
  6/3 missing detections, not all decoded centers.

## 2026-06-17 PMU and Variant-Dedup Probes

Fresh CM5 PMU run:

- Run: `metrics/cm5-pmu-runs/20260617T181641Z_8743c520649c`.
- Exact `1362` detections.
- Stage timing:
  - detect wall p95 `1.7540 ms`, max `2.0884 ms`
  - `emit_trace_cc_runs` p95 `0.8540 ms`, max `1.1442 ms`
  - `roi_quads` p95 `0.4144 ms`
  - `decode_post` p95 `0.3738 ms`
- PMU ratios:
  - IPC `2.357`
  - branch miss rate `0.168%`
  - L1D refill rate `0.840%`
  - L2D refill rate `9.378%`
  - last-level read miss rate `63.614%`
  - frontend stall per cycle `1.223%`
  - backend stall per cycle `19.246%`
  - memory accesses per retired instruction `0.078`
- Interpretation: still not branch/frontend bound. The CPU is retiring instructions well, but the remaining cost is
  backend/data movement from run/root/variant streams.

Rejected variant cap sweep:

- Run: `metrics/cm5-fastedge-runs/20260617T181740Z_8743c520649c_7bbed7162191_48cf29912424`.
- Lowering primary output cap lost detections:
  - `FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=4` -> `1359`
  - `FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=2` -> `1358`
- Lowering supplemental output cap lost detections:
  - `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_VARIANTS=48` -> `1361`
  - `FASTEDGE_LIVE_SUPPLEMENTAL_MAX_VARIANTS=32` -> `1361`
- Combined `primary4 + supplemental48` -> `1358`.
- Result: output caps are quality-critical at current detector settings.

Rejected attempted-variant cap sweep:

- Run: `metrics/cm5-fastedge-runs/20260617T181844Z_8743c520649c_7bbed7162191_48cf29912424`.
- `EIDOS_PREDECODE_MAX_ATTEMPT_VARIANTS=96` -> `1360`.
- `64` and `48` -> `1359`.
- `32` -> `1358`.
- Result: attempted cap cannot be lowered globally without replacing the detections it owns.

Rejected linear variant dedup:

- Experiment: env-gated `EIDOS_PREDECODE_LINEAR_SEEN=1` replaced the `HashSet<u128>` variant-key dedup with a
  linear key vector inside `build_predecode_quad_variants_with_scratch`.
- Short A/B:
  `metrics/cm5-fastedge-runs/20260617T182056Z_8743c520649c_c5c0b43d5d23_71dd03475dc0`.
  Exact `1362`, weak mixed result.
- Long A/B:
  `metrics/cm5-fastedge-runs/20260617T182128Z_8743c520649c_c5c0b43d5d23_71dd03475dc0`.
  Exact `1362`, but p95 worsened:
  - current mean p95 `1.7154 ms`
  - linear-seen mean p95 `1.7572 ms`
  - decode p95 also worsened (`0.3597 ms` -> `0.3727 ms`)
- Result: removed. HashSet overhead is not the limiting factor for this path.
