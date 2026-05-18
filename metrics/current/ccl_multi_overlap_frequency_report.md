# CCL Multi-Overlap Frequency Check

Source: `metrics/current/cm5/component_prefilter_current_cm5_neon_1280x800_200f.csv`

## Frame 38

Frame 38 is the current worst total frame in the CM5 gate report.

| Frame | Total | Mask | CCL | ROI | Runs | Overlap Iterations | Root Finds | Union Attempts | Parent Rewrites | Components | Prefiltered | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.337 ms | 1.533 ms | 1.739 ms | 1.064 ms | 25,644 | 17,796 | 17,796 | 608 | 551 | 7,905 | 13 | 13 | 30,351 |

## Top Total Frames

| Frame | Total | Mask | CCL | ROI | Runs | Union Attempts | Root Finds | Overlap Iterations | Components |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.337 ms | 1.533 ms | 1.739 ms | 1.064 ms | 25,644 | 608 | 17,796 | 17,796 | 7,905 |
| 0 | 4.081 ms | 1.298 ms | 1.212 ms | 1.570 ms | 19,124 | 629 | 15,796 | 15,796 | 3,389 |
| 3 | 3.589 ms | 999 us | 1.100 ms | 1.490 ms | 18,003 | 558 | 15,313 | 15,313 | 2,748 |
| 20 | 3.443 ms | 1.032 ms | 1.282 ms | 1.128 ms | 19,706 | 609 | 15,395 | 15,395 | 4,377 |
| 27 | 3.300 ms | 979 us | 1.418 ms | 902 us | 22,255 | 645 | 16,350 | 16,350 | 5,958 |
| 121 | 3.242 ms | 983 us | 1.304 ms | 955 us | 19,949 | 649 | 14,456 | 14,456 | 5,549 |
| 49 | 3.216 ms | 980 us | 1.301 ms | 934 us | 20,388 | 586 | 15,182 | 15,182 | 5,247 |
| 161 | 3.172 ms | 964 us | 1.152 ms | 1.055 ms | 17,365 | 639 | 12,634 | 12,634 | 4,787 |
| 28 | 3.145 ms | 976 us | 1.502 ms | 666 us | 23,457 | 677 | 16,826 | 16,826 | 6,691 |
| 124 | 3.145 ms | 1.017 ms | 1.357 ms | 770 us | 20,882 | 606 | 14,837 | 14,837 | 6,118 |

## Decision

Further multi-overlap union-loop extraction is not the right immediate target.
Worst frames have hundreds of union attempts but tens of thousands of runs,
overlap iterations, and root finds. Frame 38 also has high mask and ROI cost.

The next CCL work should focus on reducing per-run/overlap/root-find work or
proving whether root finds can be skipped for canonical labels. The next whole
pipeline work should focus on frame-38 mask and ROI tail causes as well.
