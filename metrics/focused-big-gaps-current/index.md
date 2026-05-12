# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [contour](contour.md) | 2 | 1920x1080 | 10.02 ms | 10.22 ms | 4.20 MiB | 0 B | 0 B |
| [filter](filter.md) | 50 | 1920x1080 | 1.71 ms | 6.84 ms | 75.25 KiB | 0 B | 0 B |
| [mask](mask.md) | 20 | 1920x1080 | 4.57 ms | 6.29 ms | 20.68 KiB | 0 B | 0 B |
