# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 150 | 1920x1080 | 52.89 us | 86.11 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 2 | 1920x1080 | 66.91 ms | 67.83 ms | 12.14 MiB | 0 B | 0 B |
| [filter](filter.md) | 191 | 1920x1080 | 606.53 us | 541.50 ms | 1.98 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 48 | 1920x1080 | 61.11 us | 39.94 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 244 | 1920x1080 | 29.23 us | 1025.72 ms | 7.91 MiB | 0 B | 0 B |
| [motion](motion.md) | 102 | 1920x1080 | 326 ns | 37.21 ms | 0 B | 0 B | 0 B |
