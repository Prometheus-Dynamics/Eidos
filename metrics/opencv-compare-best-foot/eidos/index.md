# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 44 | 1920x1080 | 7.90 ms | 31.28 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 8 | 1920x1080 | 2.14 ms | 11.21 ms | 4.20 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 566.21 us | 14.78 ms | 86.50 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 56.36 us | 2.01 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 62 | 1920x1080 | 49.49 us | 6.40 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 82.17 us | 3.06 ms | 0 B | 0 B | 0 B |
