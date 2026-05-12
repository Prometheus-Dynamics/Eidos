# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 24 | 1920x1080 | 1.40 ms | 2.02 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 9.04 ms | 9.14 ms | 1.98 MiB | 0 B | 0 B |
| [filter](filter.md) | 20 | 1920x1080 | 59.99 us | 65.98 us | 75.25 KiB | 0 B | 0 B |
| [mask](mask.md) | 20 | 1920x1080 | 2.13 ms | 2.57 ms | 20.68 KiB | 0 B | 0 B |
