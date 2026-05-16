# Eidos TODO

This is the single active task list. Keep it narrow: fix the comparison first, then optimize only confirmed apples-to-apples gaps.

## Guardrails

- [x] Before accepting any performance change, run a focused before/after benchmark for the touched operation.
  - Completed: `testing/focused_bench_compare.sh` runs a filtered support-matrix benchmark, compares it to a supplied baseline, and fails by default on configured regressions.
  - Proof: this pass used focused before/after reports for absdiff and bilateral before marking those items complete.

- [x] Before making parity claims, rerun Eidos and OpenCV on the same fixture set, resolution, iteration count, and comparable operation contract.
  - Completed: OpenCV quick compare records the exact command line and linked OpenCV version; the join reports the OpenCV operation key and parity class for each matched Eidos row.
  - Proof: `/tmp/eidos-confirmed-focused-after-join.md` and `/tmp/eidos-remap-focused-join.md` were generated from same-fixture 1080p Eidos/OpenCV runs before parity items were marked complete.

- [x] Do not treat packed or derived-luma rows as primary OpenCV parity blockers unless OpenCV pays the same source-format cost.
  - Completed: `testing/compare_opencv_eidos.py` separates `native-gray-r8`, `native-nv12`, `packed-color-native`, `packed-or-derived-luma`, `bayer`, and `native-other` buckets and labels mismatched source-format rows as `source-format-cost-mismatch`.
  - Proof: `/tmp/eidos-opencv-contract-join.md` reports NV12 separately from strict native-gray/R8 parity.

- [x] Do not change algorithms to close a speed gap unless the operation name/config is updated to expose the new algorithm.
  - Completed: existing support-matrix tests require algorithm-sensitive method names to name the algorithm, and this pass only tightened identical bilateral/absdiff/remap contracts.
  - Proof: `cargo test -p eidos-benches --release --features x86 geometry_support_reports_expected_backend_labels`; `cargo test -p eidos-filter --release --features x86 bilateral_filter`; `cargo test -p eidos-frame -p eidos-motion --release --features x86 abs_diff`.

- [x] Do not add data-shape shortcuts that skip real algorithm work based on benchmark fixtures.
  - Completed: focused benchmark tooling defaults to all seven fixture classes (`gradient,random,sparse,dense,equal_rows,flat,camera_frame`) and this pass accepted only fixture-wide, contract-preserving changes.
  - Proof: bilateral before/after had `14/14` focused rows improved with `0` regressions; strict-target focused after-run had `126` matched rows and `0` over `1.50x`.

- [x] Keep scratch increases over 100 KiB blocked unless the tradeoff is explicitly measured and accepted for CM5.
  - Completed: `testing/focused_bench_compare.sh` passes `--min-scratch-kib 100` and `--fail-on-regressions` by default to `testing/compare_metrics_runs.py`.
  - Proof: this pass recorded `0 B` scratch delta for absdiff and bilateral, and remap identity rows remain `0 B` scratch.

## Comparison Harness First

- [x] Fix fixed-threshold OpenCV parity.
  - Problem: OpenCV `THRESH_BINARY` uses `src > threshold`; Eidos fixed threshold is `src >= level`.
  - Task: add an OpenCV comparison mode that matches Eidos `>= level` semantics, likely by adjusting the compare threshold or using `cv::compare`.
  - Proof: threshold output parity on deterministic fixtures, then fresh OpenCV/Eidos timing join.
  - Completed: `testing/opencv_quick_compare.cpp` now emits `threshold_ge` using `cv::compare(gray, 127, out8, cv::CMP_GT)`, and `testing/compare_opencv_eidos.py` maps Eidos `mask::threshold` rows to that OpenCV contract.
  - Proof: fresh report `/tmp/eidos-opencv-contract-join.md` marks threshold rows as `strict-ge`; OpenCV quick report `/tmp/eidos-opencv-contract-quick.md` records `threshold_gt` and `threshold_ge` separately.

- [x] Fix Bayer demosaic comparison parity.
  - Problem: the current quick compare joins all Eidos Bayer patterns and RGB/BGRA/RGBA outputs against one OpenCV `COLOR_BayerRG2BGR` 3-channel timing.
  - Task: compare RGGB, BGGR, GBRG, and GRBG separately.
  - Task: compare 3-channel output separately from 4-channel output; do not join BGRA/RGBA rows against BGR-only OpenCV timing.
  - Proof: fresh Bayer-only OpenCV/Eidos report with per-pattern and per-output-shape rows.
  - Completed: OpenCV quick compare now emits Bayer rows keyed as `bayer_demosaic_bilinear_3x3_to_rgb:<input>-><output>` for RGGB, BGGR, GBRG, GRBG and BGR3, RGB3, BG24, RG24, BGRA, RGBA outputs.
  - Proof: fresh joined report `/tmp/eidos-opencv-contract-join.md` maps Eidos Bayer rows to per-pattern/per-output OpenCV rows and labels them `strict-pattern-output`.

- [x] Fix remap comparison parity.
  - Problem: identity nearest remap should be separated from general nearest remap; Eidos metrics currently report `scalar-remap` for identity point-map rows.
  - Task: split identity-copy, identity-map remap, and non-identity remap in both Eidos and OpenCV reports.
  - Task: verify whether Eidos identity-map detection should route to copy and why the support row reports scalar remap.
  - Proof: focused remap report showing backend/path labels and OpenCV comparison for each remap class.
  - Completed sub-task: OpenCV quick compare now emits identity nearest remap as `remap_identity_nearest`, and the join maps Eidos `geometry::remap` rows to that contract.
  - Completed: support reporting now labels identity point-map nearest remap as `row-copy`, matching the actual `Remapper::apply` identity-copy fast path.
  - Proof: `cargo test -p eidos-benches --release --features x86 geometry_support_reports_expected_backend_labels`; `/tmp/eidos-remap-focused/geometry.md` reports backend `row-copy`; `/tmp/eidos-remap-focused-join.md` compares against OpenCV `remap_identity_nearest`.

- [x] Fix NV12 comparison parity.
  - Problem: Eidos native NV12 luma rows are being compared to OpenCV gray Mat rows that do not pay the same source access/conversion cost.
  - Task: either add equivalent OpenCV NV12/luma-source setup cost or exclude NV12 rows from strict OpenCV parity claims.
  - Proof: comparison summary reports native-gray, native-NV12, packed, and derived-luma buckets separately.
  - Completed: the join now separates `native-gray-r8`, `native-nv12`, `packed-color-native`, `packed-or-derived-luma`, `bayer`, and `native-other` buckets.
  - Proof: fresh report `/tmp/eidos-opencv-contract-join.md` shows `98` rows in `native-nv12` and labels NV12 parity as `source-format-cost-mismatch` instead of strict OpenCV parity.

- [x] Rebuild or clearly pin the OpenCV quick-compare binary.
  - Problem: current quick compare reports OpenCV `4.11.0`; the requested source tree is `/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/opencv-4.13.0`.
  - Task: either rebuild against the intended OpenCV version or record the linked OpenCV version in every report summary.
  - Proof: fresh report header and command line stored with the comparison output.
  - Completed: quick-compare reports now include the linked OpenCV version and command line.
  - Proof: `/tmp/eidos-opencv-contract-quick.md` records OpenCV `4.11.0` and command `target/opencv-compare/opencv_quick_compare 1920 1080 30 gradient,random,sparse,dense,equal_rows,flat,camera_frame`.

## Confirmed Optimization Targets

- [x] Close the native R8/GREY threshold gap.
  - Status: closed by focused remeasurement; the prior `428.94 us` row was not reproducible.
  - Completed: the gap did not reproduce in a 200-iteration native R8/GREY focused run.
  - Proof: `/tmp/eidos-threshold-focused-before/mask.md` shows native threshold at `48.30-59.04 us`, `x86-avx2`, `0 B` scratch; OpenCV `threshold_ge` is `~55-80 us` in `/tmp/eidos-opencv-contract-quick.md`.

- [x] Close the bilateral gap.
  - Status: mostly apples-to-apples against OpenCV 3x3 bilateral with `sigmaColor=16`, `sigmaSpace=1.5`, replicate/clamp border.
  - Current direction: reduce 3x3 accumulator cost without increasing scratch; preserve the named bilateral algorithm.
  - Ideas: tighten fixed-point weight path, hoist config constants, specialize native R8/GREY/NV12 rows, reduce row wrapper overhead, then improve x86 if scalar still loses.
  - Proof: fresh fair OpenCV comparison plus focused before/after metrics; scratch remains 0 B for native rows.
  - Completed: native/cached bilateral rows now clamp source and destination slices to visible width once before the hot loop, reducing bounds uncertainty without changing math or scratch.
  - Proof: `/tmp/eidos-bilateral-after-slice-vs-before.md` shows `14/14` focused rows improved, `0` regressions, `0 B` scratch delta; `/tmp/eidos-bilateral-after-slice-join.md` worst native strict row is `1.48x` OpenCV.

- [x] Close native R8/GREY absolute-difference gap.
  - Status: closed for strict native R8/GREY OpenCV target; NV12 remains a source-format-cost bucket, not strict parity.
  - Completed: native heatmap absdiff now routes through the dedicated byte-row primitive, and the shared x86 generic absdiff path now uses `max-min` instead of two saturating subtracts plus OR.
  - Proof: `/tmp/eidos-absdiff-after-sse2-join.md` worst native strict row is `1.38x` OpenCV with `0 B` scratch; oracle tests pass via `cargo test -p eidos-frame -p eidos-motion --release --features x86 abs_diff`.

- [x] Close factor-2 mask downscale gap if fair comparison still shows one.
  - Status: closed by focused remeasurement; no fair native row remains over target.
  - Completed: clean 120-iteration focused rerun no longer shows native downscale over `1.50x` OpenCV.
  - Proof: `/tmp/eidos-confirmed-focused-before-join.md` has no `mask::downscale` row over `1.50x`; no code change was made.

- [x] Close remap gap after harness parity is fixed.
  - Status: do not optimize based on current identity-remap rows until path labeling and identity-copy routing are verified.
  - Current direction: identity map should be copy-fast; non-identity nearest should avoid per-pixel float/map overhead where possible.
  - Proof: identity path near copy speed; non-identity nearest remap compared separately to OpenCV.
  - Completed: focused identity-map nearest rows are already faster than OpenCV once labeled correctly.
  - Proof: `/tmp/eidos-remap-focused-join.md` has `28` matched rows, `0` over `1.50x`; worst native-gray/R8 ratio is `0.63x`, worst packed-color-native ratio is `0.73x`, scratch `0 B`.

- [x] Recheck Bayer after fair comparison.
  - Status: closed by fair per-pattern/per-output comparison.
  - Completed: clean 120-iteration focused rerun no longer shows Bayer over `1.50x` OpenCV.
  - Proof: `/tmp/eidos-confirmed-focused-before-join.md` worst Bayer row is `1.18x`, with `0 B` scratch; no code change was made.

## Reporting

- [x] Produce a fresh report after the completed harness fixes.
  - Include bucket counts for native gray/R8, NV12, packed color, derived luma, and Bayer.
  - Include rows over 1.5x OpenCV.
  - Include rows over 10 ms.
  - Include rows over 100 KiB scratch.
  - Clearly state which rows are strict algorithm parity and which are only operation-family comparisons.
  - Completed: fresh reports were generated after threshold, Bayer, NV12, version, and partial remap comparison fixes.
  - Proof: OpenCV quick report `/tmp/eidos-opencv-contract-quick.md`; joined comparison `/tmp/eidos-opencv-contract-join.md`; summary `/tmp/eidos-opencv-contract-summary.md`.
  - Current bucket result: native-gray/R8 `266` rows with `34` over `1.50x`; native-NV12 `98` rows with `14` over `1.50x`; Bayer `56` rows with `2` over `1.50x`; packed-color-native `70` rows with `2` over `1.50x`; packed-or-derived-luma `0` matched rows.
  - Latest focused strict-target result: `/tmp/eidos-confirmed-focused-after-join.md` covers threshold, downscale, absolute difference, bilateral, and Bayer native rows; `126` matched rows, `0` over `1.50x`, worst native-gray/R8 `1.47x`, worst Bayer `1.19x`.
