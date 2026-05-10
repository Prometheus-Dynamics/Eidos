# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 36 | 1920x1080 | 8.78 ms | 29.52 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 6 | 1920x1080 | 5.51 ms | 17.23 ms | 9.16 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 550.44 us | 18.47 ms | 86.50 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 47.13 us | 3.65 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 60 | 1920x1080 | 47.92 us | 14.12 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 78.39 us | 3.89 ms | 0 B | 0 B | 0 B |
