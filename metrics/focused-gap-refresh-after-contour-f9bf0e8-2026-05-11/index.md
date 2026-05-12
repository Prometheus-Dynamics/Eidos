# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 136 | camera_frame, random | 1920x1080 | 4.09 ms | 25.33 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 4 | camera_frame, random | 1920x1080 | 6.70 ms | 8.50 ms | 2.04 MiB | 0 B | 0 B |
| [filter](filter.md) | 120 | camera_frame, random | 1920x1080 | 381.49 us | 8.54 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 32 | camera_frame, random | 1920x1080 | 45.21 us | 2.49 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 124 | camera_frame, random | 1920x1080 | 46.97 us | 6.49 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 80 | camera_frame, random | 1920x1080 | 77.65 us | 3.66 ms | 0 B | 0 B | 0 B |
