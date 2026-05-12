# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 204 | camera_frame, gradient, random | 1920x1080 | 4.00 ms | 24.57 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 6 | camera_frame, gradient, random | 1920x1080 | 8.96 ms | 13.02 ms | 2.04 MiB | 0 B | 0 B |
| [filter](filter.md) | 150 | camera_frame, gradient, random | 1920x1080 | 357.41 us | 13.80 ms | 75.25 KiB | 0 B | 0 B |
| [motion](motion.md) | 60 | camera_frame, gradient, random | 1920x1080 | 144.60 us | 3.37 ms | 0 B | 0 B | 0 B |
