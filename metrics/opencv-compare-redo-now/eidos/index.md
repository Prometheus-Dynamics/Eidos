# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 44 | 1920x1080 | 7.76 ms | 30.69 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 12.50 ms | 12.66 ms | 4.20 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 552.24 us | 14.87 ms | 86.50 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 49.64 us | 1.76 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 62 | 1920x1080 | 51.18 us | 6.37 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 83.27 us | 2.90 ms | 0 B | 0 B | 0 B |
