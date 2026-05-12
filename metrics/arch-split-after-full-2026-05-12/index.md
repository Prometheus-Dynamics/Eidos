# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 154 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 516 ns | 1.96 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 35 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 3 ns | 3.11 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 1386 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 50.76 us | 24.74 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 349 ns | 15.30 ms | 4.56 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 785.82 us | 15.05 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 420 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 12.40 us | 11.94 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 1477 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 33.80 us | 25.03 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 392 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 50.67 us | 7.33 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 1736 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 25.59 us | 1831.74 ms | 9.98 MiB | 0 B | 0 B |
| [motion](motion.md) | 714 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 316 ns | 13.45 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 21 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 19.10 us | 2.35 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 42 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 47 ns | 999 ns | 0 B | 0 B | 0 B |
