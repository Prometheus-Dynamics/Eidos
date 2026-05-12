# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 88 | camera_frame, random | 1920x1080 | 4.71 ms | 24.00 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 4 | camera_frame, random | 1920x1080 | 6.75 ms | 7.83 ms | 2.04 MiB | 0 B | 0 B |
| [filter](filter.md) | 120 | camera_frame, random | 1920x1080 | 379.61 us | 7.73 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 32 | camera_frame, random | 1920x1080 | 52.98 us | 2.30 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 124 | camera_frame, random | 1920x1080 | 54.12 us | 5.77 ms | 20.68 KiB | 0 B | 0 B |
| [motion](motion.md) | 40 | camera_frame, random | 1920x1080 | 91.97 us | 3.07 ms | 0 B | 0 B | 0 B |
