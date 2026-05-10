# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 36 | 1920x1080 | 8.76 ms | 30.44 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 6 | 1920x1080 | 5.55 ms | 16.50 ms | 9.16 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 552.28 us | 17.87 ms | 86.50 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 40.55 us | 3.48 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 60 | 1920x1080 | 47.26 us | 13.60 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 79.57 us | 4.02 ms | 0 B | 0 B | 0 B |
