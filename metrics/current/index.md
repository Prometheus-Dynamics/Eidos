# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 56 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 481 ns | 1.47 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 35 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 3 ns | 3.10 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 434 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 52.42 us | 15.51 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 354 ns | 8.36 ms | 4.46 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 56 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 124.91 us | 12.29 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 224 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 11.14 us | 12.47 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 546 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 32.05 us | 19.75 ms | 30.07 KiB | 0 B | 0 B |
| [frame](frame.md) | 21 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 37.71 us | 74.91 us | 0 B | 0 B | 0 B |
| [geometry](geometry.md) | 252 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 54.00 us | 6.66 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 756 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 15.31 us | 655.65 ms | 4.00 MiB | 0 B | 0 B |
| [motion](motion.md) | 245 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 269 ns | 2.29 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 28 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 18.25 us | 5.69 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 42 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 74 ns | 1.23 us | 0 B | 0 B | 0 B |
