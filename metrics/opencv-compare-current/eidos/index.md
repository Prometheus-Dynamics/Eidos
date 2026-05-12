# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 44 | 1920x1080 | 7.85 ms | 30.51 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 10.45 ms | 10.60 ms | 8.16 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 555.36 us | 14.02 ms | 86.50 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 44.63 us | 1.96 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 62 | 1920x1080 | 45.20 us | 6.29 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 83.07 us | 3.00 ms | 0 B | 0 B | 0 B |
