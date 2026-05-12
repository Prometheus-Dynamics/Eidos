# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 88 | camera_frame, random | 1920x1080 | 4.68 ms | 24.89 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 4 | camera_frame, random | 1920x1080 | 6.52 ms | 11.63 ms | 2.04 MiB | 0 B | 0 B |
| [filter](filter.md) | 120 | camera_frame, random | 1920x1080 | 367.58 us | 8.91 ms | 75.25 KiB | 0 B | 0 B |
| [mask](mask.md) | 124 | camera_frame, random | 1920x1080 | 48.89 us | 6.15 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 40 | camera_frame, random | 1920x1080 | 80.28 us | 4.31 ms | 0 B | 0 B | 0 B |
