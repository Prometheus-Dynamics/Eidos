# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 68 | camera_frame, random | 1920x1080 | 4.69 ms | 25.10 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 4 | camera_frame, random | 1920x1080 | 6.66 ms | 8.71 ms | 2.04 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 18 | camera_frame, random | 1920x1080 | 3.94 ms | 12.49 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 12 | camera_frame, random | 1920x1080 | 3.92 ms | 25.75 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 60 | camera_frame, random | 1920x1080 | 1.07 ms | 1871.35 ms | 7.91 MiB | 0 B | 0 B |
