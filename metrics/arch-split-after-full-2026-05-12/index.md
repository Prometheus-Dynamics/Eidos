# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 154 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 451 ns | 3.22 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 35 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 4 ns | 3.02 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 1386 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 50.55 us | 24.89 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 348 ns | 15.65 ms | 4.56 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 788.51 us | 14.77 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 420 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 12.27 us | 12.01 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 1477 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 32.97 us | 24.69 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 392 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 51.43 us | 6.43 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 1736 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 25.61 us | 1832.70 ms | 9.98 MiB | 0 B | 0 B |
| [motion](motion.md) | 714 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 296 ns | 13.23 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 21 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 19.07 us | 1.86 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 42 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 50 ns | 1.05 us | 0 B | 0 B | 0 B |
