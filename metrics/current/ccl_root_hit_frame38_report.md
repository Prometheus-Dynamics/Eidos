# CCL Root Hit Frame 38 Diagnostic

Diagnostic feature: `ccl-root-hit-diagnostics`

CM5 report: `metrics/current/cm5/component_prefilter_root_hits_cm5_neon_1280x800_200f.md`
CM5 CSV: `metrics/current/cm5/component_prefilter_root_hits_cm5_neon_1280x800_200f.csv`

## Frame 38

| Frame | Total | Mask | CCL | ROI | Root Finds | Canonical Hits | Full Walks | Union Attempts | Components | Runs |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.779 ms | 952 us | 1.752 ms | 1.074 ms | 17,796 | 17,766 | 30 | 608 | 7,905 | 25,644 |

## Aggregate

| Metric | Count |
| --- | ---: |
| root_finds | 2,652,238 |
| root_canonical_hits | 2,647,503 |
| root_full_walks | 4,735 |

Canonical root hits account for about 99.82% of root finds on the 200-frame
fixture.

## Decision

The existing `find_label_u16_counted` already has an inline canonical fast path,
so the next useful work is not another root-find fast check. The remaining CCL
cost is mostly the volume of runs, overlap scans, and unavoidable per-run
bookkeeping. If root work is revisited, target fewer root-find calls rather than
faster canonical finds.
