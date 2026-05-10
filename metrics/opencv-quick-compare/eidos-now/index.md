# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 44 | 1920x1080 | 7.70 ms | 31.30 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 11.56 ms | 11.76 ms | 8.16 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 547.02 us | 14.64 ms | 86.50 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 48.51 us | 1.74 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 62 | 1920x1080 | 45.34 us | 6.41 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 76.70 us | 3.73 ms | 0 B | 0 B | 0 B |
