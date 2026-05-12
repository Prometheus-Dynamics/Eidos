# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 24 | 1920x1080 | 1.42 ms | 2.53 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 8.78 ms | 8.82 ms | 3.96 MiB | 0 B | 0 B |
| [filter](filter.md) | 20 | 1920x1080 | 1.91 ms | 1.99 ms | 75.25 KiB | 0 B | 0 B |
| [mask](mask.md) | 20 | 1920x1080 | 2.12 ms | 2.68 ms | 20.68 KiB | 0 B | 0 B |
