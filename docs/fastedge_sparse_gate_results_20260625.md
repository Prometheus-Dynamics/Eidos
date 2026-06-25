# Sparse Gate First Pass Results

Date: 2026-06-25

CM5 run:

`metrics/cm5-fastedge-runs/20260625T014729Z_0d8553dfd130_1ff61195437c_571d70fcde88`

Bridge follow-up CM5 run:

`metrics/cm5-fastedge-runs/20260625T014958Z_0d8553dfd130_8e4e6522e887_e74b04163712`

Command:

`scripts/cm5-fastedge-run.sh --preset current --threads 2 --sparse-gate-report --allow-fail`

Detector baseline in the first run:

| stage | p95 ms |
| --- | ---: |
| `detect_wall` | 2.495 |
| `internal_total` | 2.477 |
| `mask_prep` | 0.430 |
| `emit_trace_cc_runs` | 1.448 |
| `roi_quads` | 0.542 |
| `append_hull_dp_quads` | 0.323 |
| `append_boundary_extrema_quads` | 0.226 |
| `decode_post` | 0.337 |

Detector baseline in the bridge follow-up run:

| stage | p95 ms |
| --- | ---: |
| `detect_wall` | 2.629 |
| `internal_total` | 2.619 |
| `mask_prep` | 0.374 |
| `emit_trace_cc_runs` | 1.614 |
| `roi_quads` | 0.523 |
| `append_hull_dp_quads` | 0.324 |
| `append_boundary_extrema_quads` | 0.223 |
| `decode_post` | 0.355 |

Current work counters:

| counter | avg | p95 | max |
| --- | ---: | ---: | ---: |
| `cc_run_count` | 5389 | 9619 | 14276 |
| `trace_fused_run_count` | 1945 | 5887 | 6067 |
| `trace_touched_root_count` | 229 | 609 | 1419 |
| `trace_roi_count` | 35.8 | 76.4 | 94 |
| `trace_roi_frame_coverage_x10000` | 6608 | 12038 | 15075 |

## What Was Tested

The profiler runs after the current detector and scores proposed sparse gates against detections that the current detector already found. That is not a final golden-mask score, but it is a useful first requirement: a candidate gate that cannot cover known detections is not worth wiring into the detector.

Gates tested:

- bright max gates: Dacha-style "any bright pixel" sanity check.
- range gates: local max-min contrast.
- mixed mean gates: local range plus dark and bright samples around the block mean.
- transition gates: maximum adjacent horizontal/vertical luma delta.
- bridge gates: strong mixed cells plus nearby weak range cells.
- cell sizes: `16x16`, `32x8`, `16x8`, and `8x8`, all with one-cell halo.

The profiler is scalar and intentionally diagnostic. Its absolute `total_p95_ms` is not a detector speed claim. The important metrics here are coverage, active area, and active span count.

## Results

Ranked by detection-corner coverage first, then active area:

| profile | corner coverage | full bbox coverage | bbox-cell coverage | avg active area | p95 active area | avg spans | p95 spans |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `range10_32x8_h1` | 100.00% | 96.76% | 99.89% | 86.21% | 97.66% | 115 | 238 |
| `range8_8x8_h1` | 99.92% | 65.31% | 98.48% | 73.20% | 90.87% | 395 | 800 |
| `range10_16x8_h1` | 99.92% | 85.81% | 99.36% | 77.10% | 90.95% | 209 | 421 |
| `range14_16x16_h1` | 99.92% | 93.97% | 99.75% | 79.06% | 97.33% | 92 | 182 |
| `range10_16x16_h1` | 99.92% | 96.91% | 99.90% | 86.37% | 98.75% | 85 | 194 |
| `range10_8x8_h1` | 99.70% | 59.73% | 97.49% | 65.46% | 82.81% | 421 | 777 |
| `mixed5_range10_16x16_h1` | 99.41% | 91.77% | 99.47% | 77.39% | 95.00% | 99 | 186 |
| `mixed5_range10_32x8_h1` | 99.26% | 91.32% | 99.61% | 77.47% | 90.80% | 119 | 225 |
| `mixed5_range10_16x8_h1` | 98.89% | 75.23% | 98.38% | 67.74% | 83.50% | 222 | 433 |
| `mixed5_range10_8x8_h1` | 98.60% | 49.88% | 95.49% | 57.47% | 75.87% | 412 | 828 |
| `mixed8_range14_16x16_h1` | 95.22% | 83.54% | 97.76% | 70.40% | 91.66% | 109 | 215 |
| `transition12_16x16_h1` | 87.58% | 78.83% | 93.37% | 64.09% | 94.91% | 100 | 207 |
| `transition18_16x16_h1` | 71.85% | 63.99% | 79.93% | 55.25% | 92.41% | 98 | 213 |
| `brightmax180_16x16_h1` | 21.30% | 18.58% | 31.42% | 21.51% | 52.19% | 36 | 111 |
| `brightmax220_16x16_h1` | 13.44% | 12.19% | 20.70% | 10.91% | 35.00% | 22 | 73 |

Bridge follow-up profiles:

| profile | corner coverage | full bbox coverage | bbox-cell coverage | avg active area | p95 active area | avg spans | p95 spans |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `bridge_mixed5r10_weakr8_16x8_h1` | 99.77% | 88.09% | 99.43% | 74.06% | 88.95% | 175 | 330 |
| `bridge_mixed5r10_weakr8_8x8_h1` | 99.63% | 62.67% | 97.73% | 63.42% | 80.12% | 345 | 620 |
| `bridge_mixed5r10_weakr8_8x8_h0` | 94.34% | 4.99% | 75.67% | 39.93% | 65.56% | 785 | 1564 |

Bridge corner-miss frames:

| profile | miss frames | worst examples |
| --- | ---: | --- |
| `bridge_mixed5r10_weakr8_16x8_h1` | 3 | `g5-cap002` 19/20, `g5-cap003` 19/20, `g5-cap007` 17/18 |
| `bridge_mixed5r10_weakr8_8x8_h1` | 5 | `j4` 28/29, `m6` 30/31, `g5-cap002` 19/20 |
| `bridge_mixed5r10_weakr8_8x8_h0` | 30 | too brittle without halo |

## Interpretation

### Bright max gates are not viable

The Dacha-style bright-pixel gate is the wrong signal for our images. It rejects a lot of area, but it misses the overwhelming majority of known detections. This confirms that we should copy Dacha's sparse-first architecture, not its literal threshold.

### Range gates preserve tags but do not reject enough work

`range10_32x8_h1` covers all current detection corners, but it keeps 86% of the image active on average and 98% at p95. That is not enough to justify replacing the current mask/emit path.

`range10_8x8_h1` and `range8_8x8_h1` reduce active area more, but their active span counts jump to roughly 400 avg / 800 p95. That is dangerous for the current row-run architecture because span fragmentation can erase the savings from lower active area.

### Mixed gates are the most interesting first lead

`mixed5_range10_16x8_h1` and `mixed5_range10_8x8_h1` reduce active area more than range-only gates. The 8x8 version gets average active area down to 57%, but loses too many corners and produces too many spans. The 16x8 version is closer, but still misses more corners than acceptable.

The lesson is that mixed evidence is useful, but it needs either:

- a less brittle halo/bridge rule, or
- a second-stage span merge that reduces fragmentation without returning to nearly full-frame coverage.

### Bridge gates improve the tradeoff but are not safe yet

`bridge_mixed5r10_weakr8_16x8_h1` is the best bridge result so far. It cuts average active area from the safest coarse range gates' roughly 86% down to 74%, and cuts p95 active area from roughly 98% down to 89%, while keeping corner coverage at 99.77%.

That is a real direction, but not a detector-ready replacement because it still misses corners on three known frames. It also increases span count versus the 16x16 mixed/range gates. That means the next version needs to reduce fragmentation at the same time as it recovers those last corner misses.

`bridge_mixed5r10_weakr8_8x8_h1` gets active area lower, at 63% average and 80% p95, but span count jumps to 345 avg / 620 p95 and it misses five corner-covered frames. It may still be useful if paired with row-span merging, but by itself it is too fragmented.

The no-halo bridge version is useful only as a bound: it shows that the strong/weak bridge can reject much more area, but it is too brittle for our tag geometry.

### Transition-only gates are not enough

Transition gates reject more area but miss too many detections. They may still be useful as a secondary feature inside a mixed/range gate, not as the primary gate.

## Next Fair-Shot Experiments

1. Add span-aware scoring:
   - penalize active area,
   - penalize active row spans,
   - estimate row-run overhead as `active_area + k * active_row_spans`.
   The current results show active area alone is misleading.

2. Add component-aware active-cell merge:
   - merge short gaps along rows,
   - bridge one-cell holes only near strong cells,
   - avoid full halo expansion around isolated noise cells.

3. Add a fused block-stat builder:
   - one pass computes min/max/range, mixed dark/bright counts, and transition maxima for all candidate gates.
   - current profiler isolates candidates and is scalar, so absolute gate timing is not meaningful yet.

4. Try asymmetric bridge geometry:
   - 16x8 has better safety,
   - 8x8 has better selectivity,
   - a row-merged 8x8 or column-relaxed 16x8 may preserve the useful part of both.

5. If a two-level gate gets near 99.9% corner coverage with under 65-75% active area and materially lower span count, wire it into sparse row-run emission for a real `emit_trace_cc_runs` test.

## Current Judgment

The sparse-gate passes did not find a drop-in gate that is both safe and selective. They did find the next plausible direction:

- not bright max,
- not transition-only,
- not coarse range-only,
- likely mixed/range at smaller cells plus a smarter bridge/merge rule,
- with span count treated as a first-class cost.

The real performance target remains `emit_trace_cc_runs`, currently about `1.45ms p95` in this run. A sparse gate only matters if it reduces row-run/root creation enough to move that stage, not if it merely looks fast or produces a pretty mask.
