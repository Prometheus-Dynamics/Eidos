# Performance Optimization Decisions

This file is the per-crate keep/reject ledger for performance work. Each row must cite the measured run used for the decision and must avoid fixture-identity or synthetic-data shortcuts.

## `eidos-color`

| Decision | Area | Metrics | Result | Scratch | Notes |
| --- | --- | --- | --- | --- | --- |
| Keep | `JointHistogram::calculate_into` reusable exact bins | `metrics/current-color-joint-reuse-bins-2026-05-14` | Avoids per-iteration owned-result allocation in support benches while preserving exact-bin semantics | Reports real `256 KiB` exact-bin high-water | Caller-owned storage is the intended video-stream path. |
| Keep | Fixed encoded ROI conversion parity for HSV, Lab, and YCbCr | Unit coverage in `eidos-color --features x86` | ROI paths match full-frame encoded conversion output | `0 B` hot-path scratch | Correctness guard before more aggressive HSV/Lab table or x86 work. |
| Reject | Same-layout indexed generic conversion loop | `metrics/current-color-same-layout-indexed-2026-05-14` | No HSV win; `rgb_to_ycbcr BGR3->BGR3` regressed from roughly `2.58 ms` to roughly `5.26 ms` | No scratch win | Generic loop reshaping is not enough; future work needs operation/layout-specific rows. |
| Reject | HSV inverse table-hoist trial | `metrics/current-color-hsv-table-hoist-2026-05-14` | Random rows regressed from roughly `14.5-15.5 ms` to roughly `15.5-16.2 ms`; camera rows only slightly improved | `0 B` unchanged | Mixed fixture result does not justify keeping the change. |
| Keep | Bayer 3-channel status refresh | `metrics/current-bayer-refresh-2026-05-14` | 3-channel bilinear rows are roughly `0.93-1.0 ms`; active `>1.5x` gap was not reproduced materially | `0 B` | No semantic-risky rewrite justified for this pass. |

## `eidos-mask`

| Decision | Area | Metrics | Result | Scratch | Notes |
| --- | --- | --- | --- | --- | --- |
| Keep | Packed luma benchmark coverage across fixtures | Focused packed-luma pass noted in task list | No rows exceeded `10 ms` or `100 KiB` on the focused 640x360 random/flat/dense/camera pass | Depends on operation | Coverage prevents keeping data-shape-specific shortcuts. |
| Keep | Distance transform scratch reduction status | `metrics/current-distance-refresh-2026-05-14` | L1 and chessboard native `R8/GREY` rows report `0 B`; L2 uses row work buffers on non-trivial fixtures | L2 about `41.26 KiB` on non-trivial rows | Stays below the `100 KiB` target for clampable native rows. |
| Reject | Zhang-Suen neighbor deletion LUT | `metrics/current-zhang-suen-lut-2026-05-14` | Random regressed from roughly `1369 ms` to `1556-1572 ms`; equal rows from roughly `512 ms` to `671 ms` | No useful scratch win | Preserve exact predicates, but focus next on reducing candidate rows/pixels. |
| Reject | Zhang-Suen index-arithmetic cleanup | `metrics/current-zhang-suen-index-arith-x86-2026-05-14` | Did not prove a win on the focused same-fixture rerun; 1080p random was roughly `2.02-2.03 s`, equal rows `717-727 ms`, and camera/sparse/dense `16-17 ms` | Scratch unchanged at `0-32 KiB` | Reverted; the next Zhang-Suen work needs fewer candidate pixels or row/frontier state, not only local index reshaping. |
| Keep | Zhang-Suen dirty row ranges | `metrics/current-zhang-suen-dirty-rows-merged-2026-05-14`; scratch shrink checked with `metrics/current-zhang-suen-u32-row-ranges-2026-05-14` | Worst random fell to roughly `657-660 ms`, equal rows to roughly `42-43 ms`, camera to roughly `11.6 ms`, and dense to roughly `11.6 ms` on the focused 1080p rerun | Peak scratch is `60.88 KiB` after compact `u32` row ranges, under the `100 KiB` target | Keeps Zhang-Suen scalar predicates and delayed deletion semantics; only the candidate scan frontier changed from broad rectangles to expanded dirty row ranges. |

## `eidos-filter`

| Decision | Area | Metrics | Result | Scratch | Notes |
| --- | --- | --- | --- | --- | --- |
| Keep | Fused DoG radius `1/2` blur/combine path | `metrics/current-filter-dog-avx2-2026-05-14` | Native rows roughly `553-610 us`, YUYV `698-710 us`, packed-derived `830-900 us` | Row-ring scratch only | Exact binomial kernels are preserved against separate-pass oracles. |
| Keep | Gaussian AVX2 vertical combine rows | `metrics/current-filter-gaussian-avx2-final-2026-05-14` | Native rows roughly `179-203 us`, YUYV `283-299 us`, packed-derived `436-506 us` | About `11.33 KiB` native/YUYV and `16.95 KiB` packed-derived | Kept because it improves common rows without frame-scale scratch. |
| Reject | Speckle threshold-window early-out | `metrics/current-filter-speckle-threshold-shortcut-2026-05-14` | Regressed `denoise_speckles` to roughly `15-17 ms` versus current `0.63-2.08 ms` | No meaningful scratch win | Median/speckle should not add this min/max proof form. |
| Reject | CLAHE chunked histogram/output and known-total/integer table micro-trials | `metrics/current-clahe-chunked-2026-05-15`, `metrics/current-clahe-tile-total-int-round-2026-05-15`, `metrics/current-clahe-known-total-fhd30-2026-05-15`, compared with fresh same-shape control `metrics/current-clahe-fresh-baseline-fhd30-2026-05-15` | Chunking and integer table math regressed 1080p rows; known-total table setup was noise-level against the fresh control and did not move any row past the guard threshold | No scratch win; reported retained CLAHE table state stays about `1.26-1.31 KiB` in the current metrics schema | Reverted. Next CLAHE work needs fewer tile passes or a stronger histogram/output strategy, not isolated loop reshaping. |

## `eidos-draw`

| Decision | Area | Metrics | Result | Scratch | Notes |
| --- | --- | --- | --- | --- | --- |
| Keep | Packed4 additive overlay x86 row | `metrics/current-draw-additive-packed4-x86-2026-05-14` | RGBA/BGRA additive moved from roughly `7.7 ms` to `676-691 us` | `0 B` | Computes the same alpha-weighted saturating additive blend. |
| Keep | Same-layout opaque SourceOver and Replace row copies | Focused overlay reruns noted in task list | Packed3 SourceOver dropped from roughly `31-33 ms` to `144-197 us`; packed4 SourceOver remains around `0.86-0.93 ms` | `0 B` | Same-layout packed3 SourceOver is exactly Replace because source alpha is implicit `255`. |
| Keep | Same-layout opaque additive rows | `metrics/current-draw-additive-opaque-row-2026-05-14` | Same-layout packed3/RG24/BG24 additive moved from roughly `7.1 ms` to `142-159 us` | `0 B` | RGBA/BGRA variable-alpha additive remains a separate path. |
| Reject | Separate RGB3/BGR3 x86 SourceOver rows | Focused SourceOver reruns noted in task list | Unnecessary; same-layout packed3 SourceOver already routes to row copy around `130-159 us` | `0 B` | Avoids duplicating an already optimal semantic case. |

## `eidos-contour`

| Decision | Area | Metrics | Result | Scratch | Notes |
| --- | --- | --- | --- | --- | --- |
| Keep | Compact Suzuki-Abe CCOMP state | Current contour background/queue refreshes noted in task list | Keeps border-number tracing and hierarchy construction scalar while shrinking labels/visited state | Uses compact label fallback and bitset-style state | Algorithm identity remains Suzuki-Abe; next work is scans and ROI/candidate bounds. |

## `eidos-motion`

| Decision | Area | Metrics | Result | Scratch | Notes |
| --- | --- | --- | --- | --- | --- |
| Keep | Shared row-pair luma kernels | Current packed motion scalar/x86 reruns noted in task list | Scene score/report and absolute-difference paths share frame-owned pair-row helpers | Streaming paths target `0 B` | Current/previous/model byte counters must stay explicit. |

## `eidos-geometry`

| Decision | Area | Metrics | Result | Scratch | Notes |
| --- | --- | --- | --- | --- | --- |
| Pending | Remap/warp sampling plan work | None yet | Needs same-fixture OpenCV comparison before keeping changes | Plan-owned map scratch only | Avoid changing border or interpolation semantics while closing warp gaps. |

## `eidos-frame` And Shared Kernels

| Decision | Area | Metrics | Result | Scratch | Notes |
| --- | --- | --- | --- | --- | --- |
| Keep | Shared luma, byte, threshold, histogram, SAD, and row-ring helpers | Covered by consuming crate tests and focused reruns | Centralizes repeated packed/native row work | Depends on helper; streaming helpers target `0 B` | New helpers need padded-stride and odd-width parity before consumers rely on them. |

## Decision Requirements

Before a new row is added here:

- Compare against the previous focused run with `testing/compare_metrics_runs.py` or rerun the same operation/format/fixture set.
- Keep only if random and camera-like fixtures move in the right direction or the tradeoff is explicitly documented.
- Record scratch delta separately from time delta.
- State whether algorithm identity, border behavior, and rounding policy are unchanged.
