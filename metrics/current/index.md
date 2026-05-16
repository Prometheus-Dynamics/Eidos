# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 56 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 485 ns | 1.67 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 35 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 3 ns | 3.19 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 434 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 54.88 us | 15.62 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 357 ns | 8.21 ms | 4.46 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 56 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 128.88 us | 12.36 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 224 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 11.56 us | 13.02 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 546 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 40.01 us | 12.63 ms | 30.07 KiB | 0 B | 0 B |
| [frame](frame.md) | 21 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 36.20 us | 62.35 us | 0 B | 0 B | 0 B |
| [geometry](geometry.md) | 252 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 56.68 us | 7.43 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 756 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 18.41 us | 678.00 ms | 3.96 MiB | 0 B | 0 B |
| [motion](motion.md) | 245 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 338 ns | 2.61 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 28 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 18.70 us | 6.20 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 42 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 67 ns | 622 ns | 0 B | 0 B | 0 B |
