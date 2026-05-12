# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 132 | camera_frame, gradient, random | 1920x1080 | 4.72 ms | 24.18 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 24 | camera_frame, gradient, random | 1920x1080 | 990.79 us | 13.60 ms | 3.96 MiB | 0 B | 0 B |
| [draw](draw.md) | 18 | camera_frame, gradient, random | 1920x1080 | 115.79 us | 213.48 us | 0 B | 0 B | 0 B |
| [filter](filter.md) | 210 | camera_frame, gradient, random | 1920x1080 | 548.24 us | 41.81 ms | 3.96 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 48 | camera_frame, gradient, random | 1920x1080 | 44.28 us | 1.99 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 306 | camera_frame, gradient, random | 1920x1080 | 48.19 us | 27.86 ms | 22.50 KiB | 0 B | 0 B |
| [motion](motion.md) | 150 | camera_frame, gradient, random | 1920x1080 | 76.80 us | 5.45 ms | 5.66 KiB | 0 B | 0 B |
