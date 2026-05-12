# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 34 | 1920x1080 | 4.73 ms | 9.38 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 4 | 1920x1080 | 1.09 ms | 9.49 ms | 5.93 MiB | 0 B | 0 B |
| [filter](filter.md) | 50 | 1920x1080 | 1.71 ms | 6.91 ms | 75.25 KiB | 0 B | 0 B |
| [mask](mask.md) | 20 | 1920x1080 | 4.55 ms | 6.72 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 79.37 us | 4.24 ms | 0 B | 0 B | 0 B |
