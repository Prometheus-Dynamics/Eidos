# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 132 | camera_frame, gradient, random | 1920x1080 | 4.02 ms | 23.51 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 6 | camera_frame, gradient, random | 1920x1080 | 9.05 ms | 12.62 ms | 2.04 MiB | 0 B | 0 B |
| [filter](filter.md) | 180 | camera_frame, gradient, random | 1920x1080 | 372.00 us | 8.27 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 48 | camera_frame, gradient, random | 1920x1080 | 39.95 us | 1.86 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 186 | camera_frame, gradient, random | 1920x1080 | 44.95 us | 5.93 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 60 | camera_frame, gradient, random | 1920x1080 | 71.81 us | 4.08 ms | 0 B | 0 B | 0 B |
