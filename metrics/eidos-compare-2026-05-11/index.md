# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 68 | 1920x1080 | 2.16 ms | 8.66 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 4 | 1920x1080 | 1.23 ms | 9.74 ms | 3.96 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 273.07 us | 5.79 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 44.91 us | 1.77 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 62 | 1920x1080 | 45.56 us | 6.04 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 76.81 us | 4.06 ms | 0 B | 0 B | 0 B |
