# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 36 | 1920x1080 | 8.67 ms | 29.58 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 4 | 1920x1080 | 5.45 ms | 17.07 ms | 9.17 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 549.03 us | 17.84 ms | 2.06 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 58.22 us | 3.56 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 60 | 1920x1080 | 44.87 us | 14.07 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 79.50 us | 4.05 ms | 0 B | 0 B | 0 B |
