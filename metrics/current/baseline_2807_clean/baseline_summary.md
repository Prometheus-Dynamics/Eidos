# Clean Baseline - 2026-05-23

Input video kept at `metrics/current/input/recording_7d7ca24f.mp4`.

The old generated benchmark/video tree was removed. The old 2807 reference was preserved only in `/tmp/eidos_clean_slate_keep` while checking the mismatch.

## Legacy 2807 Target

This is the better saved detector behavior we should anchor against:

| Detector | Detections | Detection frames | Avg | P50 | P95 | P99 | Max | Mask | CCL | ROI | Decode |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| legacy 2807 target | 2807 | 1700 | 1.15-1.16 ms | 1.07-1.08 ms | 1.63 ms | 2.04-2.12 ms | 5.15-5.57 ms | ~643-659 us | ~190-192 us | ~272 us | ~42 us |

## Fresh Remeasure

| Run | Detections | Detection frames | Avg | P50 | P95 | P99 | Max | Mask | CCL | ROI | Decode |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `current_sweep5` | 2765 | 1674 | 1.42 ms | 1.36 ms | 1.98 ms | 2.35 ms | 5.98 ms | 714.16 us | 328.59 us | 341.73 us | 37.10 us |
| `current_best_hamming` | 2878 | 1726 | 1.44 ms | 1.37 ms | 1.99 ms | 2.48 ms | 5.44 ms | 710.66 us | 327.43 us | 349.02 us | 50.45 us |

## Mismatch Versus Legacy 2807

| Run | Frame ID diffs | Missing ID occurrences | Extra ID occurrences |
| --- | ---: | ---: | ---: |
| `current_sweep5` | 357 | 214 | 172 |
| `current_best_hamming` | 392 | 181 | 252 |

## Baseline Decision

Do not treat either fresh run as the corrected 2807 baseline yet. They are clean remeasures, but they do not reproduce the old 2807 detector behavior.

The first task is to recover why the legacy path had both better detection count and much lower `ccl_roi_select` time. The clearest regression is CCL:

| Stage | Legacy 2807 | Fresh current | Delta |
| --- | ---: | ---: | ---: |
| `ccl_roi_select` | ~191 us | ~328 us | +137 us |
| `roi_quads` | ~272 us | ~342 us | +70 us |
| `mask_prep` | ~650 us | ~714 us | +64 us |

## Speed-Up Leads

1. Recover or reimplement the old CCL fast path first. This is the biggest unexplained regression and does not require quality tradeoffs.
2. Audit current ROI materialization and quad tracing against the old path. ROI is also about 70 us slower now.
3. Keep `mean3x3-best-hamming` as a robustness candidate, but it is not the baseline because it adds many extra IDs.
4. Add an explicit full-video ID-set comparison gate for every speed experiment so a faster run cannot silently become the baseline if it loses detections.
