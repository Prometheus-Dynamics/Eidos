# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 24 | 1920x1080 | 1.41 ms | 2.03 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 44.27 us | 44.88 us | 448 B | 0 B | 0 B |
| [filter](filter.md) | 20 | 1920x1080 | 59.81 us | 65.17 us | 75.25 KiB | 0 B | 0 B |
| [mask](mask.md) | 20 | 1920x1080 | 2.17 ms | 2.39 ms | 20.68 KiB | 0 B | 0 B |
