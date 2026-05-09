# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 150 | 1920x1080 | 51.61 us | 56.25 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 66.52 ms | 67.64 ms | 12.14 MiB | 0 B | 0 B |
| [filter](filter.md) | 191 | 1920x1080 | 599.76 us | 505.99 ms | 1.98 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 48 | 1920x1080 | 52.96 us | 40.67 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 244 | 1920x1080 | 25.56 us | 1026.45 ms | 7.91 MiB | 0 B | 0 B |
| [motion](motion.md) | 102 | 1920x1080 | 344 ns | 41.85 ms | 0 B | 0 B | 0 B |
