# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 44 | 1920x1080 | 7.87 ms | 30.67 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 11.78 ms | 12.19 ms | 8.16 MiB | 0 B | 0 B |
| [filter](filter.md) | 100 | 1920x1080 | 571.99 us | 24.85 ms | 3.96 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 54.32 us | 1.79 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 62 | 1920x1080 | 47.12 us | 6.09 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 40 | 1920x1080 | 79.55 us | 4.36 ms | 0 B | 0 B | 0 B |
