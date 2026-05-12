# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 154 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 518 ns | 1.86 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 35 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 3 ns | 3.06 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 1386 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 51.38 us | 24.90 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 359 ns | 15.05 ms | 4.56 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 789.87 us | 15.22 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 420 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 12.26 us | 12.65 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 1477 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 34.48 us | 24.89 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 392 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 51.78 us | 6.53 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 1736 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 25.51 us | 1834.38 ms | 9.98 MiB | 0 B | 0 B |
| [motion](motion.md) | 714 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 291 ns | 13.69 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 21 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 18.01 us | 2.02 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 42 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 48 ns | 962 ns | 0 B | 0 B | 0 B |
