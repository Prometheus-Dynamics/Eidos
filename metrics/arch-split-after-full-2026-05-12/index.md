# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 154 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 483 ns | 2.09 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 35 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 4 ns | 3.10 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 1386 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 49.98 us | 24.59 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 348 ns | 15.91 ms | 4.56 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 791.34 us | 15.96 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 420 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 12.29 us | 13.18 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 1477 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 33.17 us | 24.93 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 392 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 51.45 us | 7.21 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 1736 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 25.53 us | 1838.10 ms | 9.98 MiB | 0 B | 0 B |
| [motion](motion.md) | 714 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 266 ns | 12.98 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 21 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 19.14 us | 1.96 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 42 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 43 ns | 1.28 us | 0 B | 0 B | 0 B |
