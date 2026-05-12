# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 72 | camera_frame, gradient, random | 1920x1080 | 4.57 ms | 5.90 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 30 | camera_frame, gradient, random | 1920x1080 | 9.97 ms | 17.38 ms | 3.96 MiB | 0 B | 0 B |
| [mask](mask.md) | 120 | camera_frame, gradient, random | 1920x1080 | 13.53 ms | 30.00 ms | 22.50 KiB | 0 B | 0 B |
| [motion](motion.md) | 60 | camera_frame, gradient, random | 1920x1080 | 145.90 us | 3.62 ms | 0 B | 0 B | 0 B |
