# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 36 | 1920x1080 | 9.65 ms | 30.53 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 16.25 ms | 16.28 ms | 9.17 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 577.06 us | 62.47 ms | 2.06 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 40.96 us | 4.82 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 60 | 1920x1080 | 50.69 us | 60.95 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 90.12 us | 6.00 ms | 0 B | 0 B | 0 B |
