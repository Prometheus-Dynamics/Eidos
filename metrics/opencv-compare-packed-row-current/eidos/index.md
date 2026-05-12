# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 44 | 1920x1080 | 4.42 ms | 8.85 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 11.56 ms | 12.40 ms | 4.20 MiB | 0 B | 0 B |
| [filter](filter.md) | 60 | 1920x1080 | 557.30 us | 14.47 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 16 | 1920x1080 | 41.46 us | 2.03 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 62 | 1920x1080 | 50.30 us | 6.48 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 20 | 1920x1080 | 85.59 us | 3.09 ms | 0 B | 0 B | 0 B |
