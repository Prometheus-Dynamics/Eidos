# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 36 | 1920x1080 | 8.10 ms | 29.92 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 16.68 ms | 17.06 ms | 9.16 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 553.27 us | 16.24 ms | 86.50 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 69.18 us | 2.15 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 62 | 1920x1080 | 51.12 us | 6.21 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 30 | 1920x1080 | 159.49 us | 4.88 ms | 0 B | 0 B | 0 B |
