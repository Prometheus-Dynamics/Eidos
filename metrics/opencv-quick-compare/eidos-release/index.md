# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 36 | 1920x1080 | 8.67 ms | 29.89 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 6 | 1920x1080 | 5.39 ms | 16.55 ms | 9.16 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 550.09 us | 18.52 ms | 86.50 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 50.88 us | 3.75 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 60 | 1920x1080 | 46.68 us | 13.60 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 83.83 us | 3.83 ms | 0 B | 0 B | 0 B |
