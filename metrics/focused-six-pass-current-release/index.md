# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 198 | 1920x1080 | 57.14 us | 9.77 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 19 | 1920x1080 | 462 ns | 12.37 ms | 4.20 MiB | 0 B | 0 B |
| [filter](filter.md) | 211 | 1920x1080 | 577.76 us | 29.02 ms | 3.96 MiB | 0 B | 0 B |
| [mask](mask.md) | 248 | 1920x1080 | 26.97 us | 1031.35 ms | 7.91 MiB | 0 B | 0 B |
