# Exact Banded CCL Band Sweep

- fixture: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800, 200 frames, x86 release, `--features x86`
- mask mode: `box-high-pass`
- filter: min_width=20, min_height=20, min_area=200

| Bands | CCL Avg | CCL P50 | CCL P95 | Finalize Avg | Pipeline ROI Total Avg | Scratch Avg | Scratch Max |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| current non-banded | 3.49 ms | 3.44 ms | 4.41 ms | 200.63 us | 4.74 ms | 205,469 B | 232,448 B |
| 2 | 3.47 ms | 3.44 ms | 4.35 ms | 148.40 us | 4.13 ms | 374,786 B | 403,520 B |
| 3 | 3.47 ms | 3.42 ms | 4.41 ms | 148.37 us | 4.13 ms | 329,610 B | 350,896 B |
| 4 | 3.40 ms | 3.35 ms | 4.36 ms | 143.14 us | 4.01 ms | 339,367 B | 365,696 B |
| 6 | 3.46 ms | 3.42 ms | 4.37 ms | 166.33 us | 4.06 ms | 315,810 B | 338,272 B |
| 8 | 3.48 ms | 3.46 ms | 4.28 ms | 175.58 us | 4.11 ms | 315,606 B | 339,584 B |

Result: 4 bands is the best local speed point for this fixture. Higher band counts reduce average retained scratch modestly, but extra boundary/final merge work costs more than it saves in scan time.

Reports:
- `metrics/current/ccl_banded_baseline_run_length_x86_1280x800_200f.md`
- `metrics/current/ccl_banded_2bands_x86_1280x800_200f.md`
- `metrics/current/ccl_banded_3bands_x86_1280x800_200f.md`
- `metrics/current/ccl_banded_merge_cleanup_noprealloc_x86_1280x800_200f.md`
- `metrics/current/ccl_banded_6bands_x86_1280x800_200f.md`
- `metrics/current/ccl_banded_8bands_x86_1280x800_200f.md`
