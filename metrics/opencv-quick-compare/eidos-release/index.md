# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 36 | 1920x1080 | 20.50 ms | 57.78 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 69.30 ms | 70.38 ms | 12.14 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 10.36 ms | 402.59 ms | 1.98 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 55.91 us | 3.66 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 60 | 1920x1080 | 58.39 us | 159.79 ms | 15.00 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 84.61 us | 6.06 ms | 0 B | 0 B | 0 B |
