# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 36 | 1920x1080 | 8.56 ms | 29.68 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 4 | 1920x1080 | 5.49 ms | 17.10 ms | 9.17 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 549.62 us | 18.12 ms | 2.06 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 47.27 us | 3.61 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 60 | 1920x1080 | 45.20 us | 13.57 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 83.25 us | 4.00 ms | 0 B | 0 B | 0 B |
