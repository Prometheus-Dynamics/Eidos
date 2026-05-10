# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [filter](filter.md) | 10 | 1920x1080 | 16.80 ms | 65.97 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 20 | 1920x1080 | 6.67 ms | 57.86 ms | 7.50 KiB | 0 B | 0 B |
