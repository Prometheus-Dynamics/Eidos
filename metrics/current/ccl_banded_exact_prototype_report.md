# Exact Banded CCL Prototype

- fixture: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800, 200 frames, x86 release, `--features x86`
- mask mode: `box-high-pass`
- filter: min_width=20, min_height=20, min_area=200

| Path | CCL Avg | CCL P50 | CCL P95 | Finalize Avg | Kept Avg | Scratch Avg | Scratch Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| current run-length | 3.49 ms | 3.44 ms | 4.41 ms | 200.63 us | 46.95 | 205,469 B | 232,448 B |
| exact 4-band prototype | 3.40 ms | 3.35 ms | 4.37 ms | 145.06 us | 46.95 | 339,367 B | 365,696 B |

The prototype processes bands sequentially, keeps only compact component ids and first/last row boundary runs, then merges adjacent-band labels before applying the component filter. That preserves components which are below threshold inside a band but valid after cross-band merge.

Current readout: runtime is slightly better on this fixture, but retained scratch is worse because the prototype allocates per-band component and boundary vectors. The next useful work is storage reuse / retained buffers for `CclBandOutput` and boundary vectors, not more algorithm churn.

Reports:
- `metrics/current/ccl_banded_baseline_run_length_x86_1280x800_200f.md`
- `metrics/current/ccl_banded_4bands_x86_1280x800_200f.md`
