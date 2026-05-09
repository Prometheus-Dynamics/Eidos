# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 36 | 1920x1080 | 211.62 ms | 264.99 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 1338.63 ms | 1343.55 ms | 12.14 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 97.87 ms | 1922.98 ms | 1.98 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 125.66 us | 48.17 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 60 | 1920x1080 | 24.06 ms | 1137.28 ms | 15.00 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 21.59 ms | 139.48 ms | 0 B | 0 B | 0 B |
