# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 136 | camera_frame, random | 1920x1080 | 4.08 ms | 25.31 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 4 | camera_frame, random | 1920x1080 | 6.70 ms | 7.79 ms | 2.04 MiB | 0 B | 0 B |
| [filter](filter.md) | 120 | camera_frame, random | 1920x1080 | 384.14 us | 8.91 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 32 | camera_frame, random | 1920x1080 | 45.55 us | 1.85 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 124 | camera_frame, random | 1920x1080 | 47.55 us | 6.38 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 80 | camera_frame, random | 1920x1080 | 78.06 us | 4.29 ms | 0 B | 0 B | 0 B |
