# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 36 | 1920x1080 | 8.66 ms | 30.34 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 4 | 1920x1080 | 5.45 ms | 17.33 ms | 9.17 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 550.04 us | 17.83 ms | 86.50 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 44.75 us | 3.63 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 60 | 1920x1080 | 46.32 us | 14.06 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 80.29 us | 3.95 ms | 0 B | 0 B | 0 B |
