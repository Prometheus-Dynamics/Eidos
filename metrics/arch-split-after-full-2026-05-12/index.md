# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 154 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 450 ns | 2.02 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 35 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 4 ns | 3.08 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 1386 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 50.82 us | 26.11 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 348 ns | 15.37 ms | 4.56 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 793.52 us | 15.41 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 420 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 12.44 us | 12.05 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 1477 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 29.21 us | 25.12 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 392 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 51.62 us | 7.73 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 1736 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 25.52 us | 1834.08 ms | 9.98 MiB | 0 B | 0 B |
| [motion](motion.md) | 714 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 340 ns | 13.97 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 21 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 19.14 us | 1.91 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 42 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 53 ns | 740 ns | 0 B | 0 B | 0 B |
