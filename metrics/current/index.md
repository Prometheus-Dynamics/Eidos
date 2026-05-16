# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 56 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 471 ns | 1.93 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 35 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 3 ns | 3.14 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 434 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 55.77 us | 15.42 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 353 ns | 8.28 ms | 4.46 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 56 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 129.84 us | 12.23 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 224 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 11.46 us | 12.41 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 546 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 42.61 us | 13.51 ms | 30.07 KiB | 0 B | 0 B |
| [frame](frame.md) | 21 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 37.04 us | 79.36 us | 0 B | 0 B | 0 B |
| [geometry](geometry.md) | 252 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 55.48 us | 6.94 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 756 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 15.23 us | 763.77 ms | 3.96 MiB | 0 B | 0 B |
| [motion](motion.md) | 245 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 389 ns | 2.41 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 28 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 19.48 us | 5.76 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 42 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 75 ns | 660 ns | 0 B | 0 B | 0 B |
