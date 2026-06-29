# Mask Candidate Report - 2026-06-28

This is the integrated mask-candidate pass across Bradley/Roth, sparse threshold,
sparse local contrast, local-stat, and morphology families.

Decode is excluded from all timings. CM5 timings were produced from a freshly
cross-built aarch64 binary, uploaded to the device, and SHA verified before run.

## Artifacts

- CM5 timings: `target/mask_candidate_suite_cm5_integrated_20260628_230653/timings.csv`
- CM5 backend support: `target/mask_candidate_suite_cm5_integrated_20260628_230653/backend_support.csv`
- CM5 visual sheet: `target/mask_candidate_suite_cm5_integrated_20260628_230653/mask_candidate_sheet.png`
- CM5 visual columns: `target/mask_candidate_suite_cm5_integrated_20260628_230653/visual_columns.csv`
- CM5 case order: `target/mask_candidate_suite_cm5_integrated_20260628_230653/case_order.csv`
- CM5 binary SHA: `target/mask_candidate_suite_cm5_integrated_20260628_230653/local_bin.sha256`
- Local quality and x86 timing smoke: `target/mask_candidate_suite_integrated_final_local_20260628_230456/`
- Full CM5 all-candidate visual sheet: `target/mask_candidate_suite_cm5_full_visual_20260628_232242/mask_candidate_all_sheet.png`
- Full CM5 all-candidate column map: `target/mask_candidate_suite_cm5_full_visual_20260628_232242/visual_columns_all.csv`
- Corrected CM5 labeled filtered visual sheet, dropping candidates where any output frame is 50% white or more, or 95% black or more: `target/mask_candidate_suite_cm5_labeled_whiteblack_20260629_000150/mask_candidate_filtered_sheet.png`
- Corrected CM5 labeled filtered column map: `target/mask_candidate_suite_cm5_labeled_whiteblack_20260629_000150/visual_columns_filtered.csv`
- Corrected CM5 white/black filter audit: `target/mask_candidate_suite_cm5_labeled_whiteblack_20260629_000150/visual_filter_report.csv`
- Full local x86/SIMD/Rayon visual sheet: `target/mask_candidate_suite_full_visual_20260628_232059/mask_candidate_all_sheet.png`
- Full local x86/SIMD/Rayon column map: `target/mask_candidate_suite_full_visual_20260628_232059/visual_columns_all.csv`

CM5 binary hash:

```text
aea62bc3e793fc827ec3861d1f20b935ba855c645803b236a3a46e9161861859  target/aarch64-unknown-linux-gnu/release/mask_candidate_suite
```

Corrected CM5 filtered visual run binary hash:

```text
440d1173c03fc970c08ba5ae53a8f6e1c3511a8c618551467447f06f803d2f8c  target/aarch64-unknown-linux-gnu/release/mask_candidate_suite
440d1173c03fc970c08ba5ae53a8f6e1c3511a8c618551467447f06f803d2f8c  /tmp/mask_candidate_suite_cm5_labeled_whiteblack_20260629_000150.bin
```

CM5 run settings:

- Dataset: `/var/lib/helios/eidos-opencv-neon/eidos/stills/local78_20260605`
- Cases: 78
- Repeats: 3
- Warmup: 1
- Rayon: `RAYON_NUM_THREADS=2`
- Features: `rayon,neon,simd`

The visual sheet columns are defined by `visual_columns.csv`:

| column | family | source candidate | backend |
|---:|---|---|---|
| 0 | input | input | raw |
| 1 | bradley_roth | `bradley_rolling_runs_fast_w127_t18` visualized as Bradley mask | rayon |
| 2 | sparse_emit | `sparse_threshold_mask_t96` | neon |
| 3 | local_stats | `local_stats_sauvola_mask_w45_k340_r128` | rayon |
| 4 | morphology | `morph_dark_mask_w45_r28_c24` | neon |

The full comparison sheet is `mask_candidate_all_sheet.png`. It is intentionally
wide: `3360x4215` at `--cell-width 80`, with one input column plus every timed
candidate/backend column. Use `visual_columns_all.csv` as the authoritative map.
The CM5 full sheet has 42 CSV rows: header + input + 40 candidate/backend visual
columns.

The corrected filtered comparison sheet is `mask_candidate_filtered_sheet.png`.
It was generated on CM5 at `2640x12715` with `--cell-width 240`, and now includes
column labels in the PNG itself. The filter rule is per-output-frame: if a
candidate produces any frame with 50% white pixels or more, or 95% black pixels
or more, that candidate is removed from the filtered sheet. The corrected
filtered sheet has 12 CSV rows: header + input + 10 kept candidate/backend visual
columns.

## CM5 Timing Summary

Key rows from the current CM5 run:

| family | candidate | backend | avg ms | p50 ms | p90 ms | p95 ms | p99 ms | max ms |
|---|---|---|---:|---:|---:|---:|---:|---:|
| sparse_emit | `sparse_threshold_mask_t96` | neon | 0.159 | 0.088 | 0.252 | 0.296 | 0.490 | 0.642 |
| sparse_emit | `sparse_threshold_chunk_runs_t96_c32` | scalar | 0.556 | 0.286 | 0.857 | 1.114 | 1.198 | 1.205 |
| sparse_emit | `sparse_threshold_runs_t96` | simd | 0.557 | 0.285 | 0.857 | 1.113 | 1.198 | 1.217 |
| sparse_emit | `sparse_threshold_mask_t96` | scalar | 0.681 | 0.346 | 1.033 | 1.367 | 1.371 | 1.383 |
| sparse_emit | `sparse_threshold_runs_t96` | neon | 0.955 | 0.483 | 1.465 | 1.907 | 2.026 | 2.036 |
| bradley_roth | `bradley_rolling_runs_fast_w127_t18` | rayon | 4.811 | 2.562 | 7.705 | 9.573 | 10.144 | 10.324 |
| bradley_roth | `bradley_rolling_runs_fast_w127_t18` | scalar | 5.247 | 2.648 | 8.060 | 10.565 | 10.731 | 10.768 |
| sparse_emit | `sparse_local_contrast_mask_c24_r2` | rayon | 9.488 | 5.495 | 14.547 | 19.416 | 20.349 | 20.448 |
| local_stats | `local_stats_sauvola_mask_w45_k340_r128` | rayon | 11.615 | 6.491 | 18.327 | 22.692 | 24.353 | 24.529 |
| local_stats | `local_stats_sauvola_runs_w45_k340_r128` | scalar | 11.769 | 5.953 | 17.851 | 23.647 | 23.702 | 23.717 |
| morphology | `morph_dark_mask_w45_r28_c24` | rayon | 15.240 | 8.436 | 24.559 | 32.544 | 34.004 | 34.278 |
| morphology | `morph_dark_mask_w45_r28_c24` | neon | 26.153 | 14.472 | 40.220 | 56.669 | 60.115 | 60.435 |
| morphology | `morph_dark_mask_w45_r28_c24` | scalar | 27.970 | 15.631 | 43.701 | 60.626 | 63.437 | 63.610 |

Full timings are in `timings.csv`.

## Quality Summary

Quality was scored locally against:

`target/golden_masks_geometry_darkmodules_20260625_234545/solid_masks`

The quality rows include both the timed candidate and the visual candidate used
for scoring, so run-only candidates are not silently treated as byte-mask output.

| family | representative | IoU | precision | recall | F1 |
|---|---|---:|---:|---:|---:|
| bradley_roth | `bradley_rolling_mask_w127_t18` | 0.5391 | 0.6926 | 0.7088 | 0.7006 |
| local_stats | `local_stats_sauvola_mask_w45_k340_r128` | 0.5052 | 0.8481 | 0.5555 | 0.6713 |
| morphology | `morph_dark_mask_w45_r28_c24` | 0.4638 | 0.5524 | 0.7432 | 0.6337 |
| sparse_emit | `sparse_threshold_mask_t96` | 0.3454 | 0.3971 | 0.7261 | 0.5134 |
| morphology | `morph_range_mask_w63_r32_c32` | 0.3238 | 0.3337 | 0.9158 | 0.4892 |
| sparse_emit | `sparse_local_contrast_mask_c24_r2` | 0.2216 | 0.5413 | 0.2729 | 0.3628 |
| morphology | `morph_bright_mask_w45_r28_c24` | 0.1635 | 0.2250 | 0.3744 | 0.2811 |

Read: Bradley/Roth remains the best mask by F1, Sauvola is the best high-precision
mask, dark morphology is the best morphology mask, and sparse threshold is the
only fast CM5 path but is noisy.

## Backend Coverage

The suite emits `backend_support.csv` so native versus fallback cannot be inferred
from a backend name.

Current native coverage:

| family | native backend coverage |
|---|---|
| Bradley/Roth | scalar and Rayon for mask/runs/runs_fast; SIMD and NEON are fallback |
| Sparse threshold | scalar, SIMD, NEON, Rayon on CM5; scalar, SIMD, x86, Rayon locally |
| Sparse local contrast | scalar and Rayon; SIMD and NEON are fallback |
| Local stats | scalar and Rayon only; SIMD/NEON/x86 routes are fallback because they use the scalar row emitter |
| Morphology | scalar, NEON row emit, Rayon; SIMD is fallback on CM5; x86 row emit validated locally |

No timed row in the current CM5 run is labeled `scalar_fallback`.

## What Changed

- Moved the candidate implementations into shared `eidos-mask` code:
  `crates/mask/src/mask_candidates.rs`.
- Added the consolidated all78 suite:
  `crates/benches/src/bin/mask_candidate_suite.rs`.
- Added backend implementation labels and `backend_support.csv`.
- Added visual-column metadata and representative visual sheets.
- Added scalar, Rayon, NEON, x86, and SIMD where they were real enough to time.
- Rejected misleading timed fallback rows after integration review.

Algorithm-specific results:

- Bradley/Roth: scalar rolling path and Rayon run paths are implemented. It is
  the quality winner, but still around `9.6 ms` p95 on CM5 with Rayon.
- Sparse threshold: the NEON byte-mask path is the speed winner at `0.296 ms`
  p95 on CM5. Direct NEON run emission is much slower at about `1.91 ms` p95.
- Sparse local contrast: separable row min/max and Rayon are implemented, but
  quality is weak and CM5 p95 is still about `19.4 ms`.
- Local stats: scalar row emission was made parity-safe and Rayon mask emission
  was added, but CM5 p95 is still about `22.7 ms` for Sauvola mask.
- Morphology: materialized min/max buffers, NEON/x86 row emit, and Rayon
  morphology were implemented. Dark morphology has reasonable quality, but CM5
  p95 remains about `32.5 ms` even with Rayon.

## Current Conclusion

There is no newly discovered mask that is both high quality and near the sub-ms
target on CM5. The practical split is still:

- Speed path: sparse threshold NEON, `0.296 ms` p95, poor precision.
- Quality path: Bradley/Roth or Sauvola, much too slow full-frame.
- Best morphology path: dark morphology, acceptable-ish quality but too slow.

The most useful future direction is not another full-frame mask sweep. The data
points to a hybrid/tiled design: use the fast sparse threshold/NEON mask as a
cheap locator, then run Bradley/Sauvola/dark morphology only inside active tile
bands or candidate regions. Full-frame high-quality adaptive masks remain too
expensive on CM5.

## Verification

Passed:

```bash
cargo check -p eidos-mask --features rayon,simd,x86 --release
cargo check -p eidos-benches --bin mask_candidate_suite --features rayon,simd,x86 --release
cargo check -p eidos-mask --target aarch64-unknown-linux-gnu --features rayon,simd,neon --release
RUSTFLAGS='-C target-cpu=cortex-a76' cross build --release --target aarch64-unknown-linux-gnu \
  -p eidos-benches --bin mask_candidate_suite --features rayon,neon,simd
```

Known blocker:

- `cargo test -p eidos-mask ...` is still blocked by an unrelated existing test
  initializer error in `crates/mask/src/labeled_rowrun_range.rs`.
