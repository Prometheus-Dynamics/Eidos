# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 136 | camera_frame, random | 1920x1080 | 4.15 ms | 25.13 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 4 | camera_frame, random | 1920x1080 | 6.56 ms | 10.60 ms | 2.04 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 18 | camera_frame, random | 1920x1080 | 9.74 ms | 88.44 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 172 | camera_frame, random | 1920x1080 | 383.85 us | 25.22 ms | 75.25 KiB | 0 B | 0 B |
| [mask](mask.md) | 184 | camera_frame, random | 1920x1080 | 27.93 us | 1759.49 ms | 7.91 MiB | 0 B | 0 B |
