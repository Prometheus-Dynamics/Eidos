# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 56 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 510 ns | 2.05 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 35 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 3 ns | 3.16 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 434 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 55.75 us | 15.55 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 357 ns | 8.46 ms | 4.46 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 56 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 128.95 us | 12.64 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 224 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 11.26 us | 12.83 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 546 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 40.30 us | 12.03 ms | 30.07 KiB | 0 B | 0 B |
| [frame](frame.md) | 21 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 38.55 us | 94.52 us | 0 B | 0 B | 0 B |
| [geometry](geometry.md) | 252 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 55.39 us | 7.55 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 756 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 18.28 us | 692.46 ms | 3.96 MiB | 0 B | 0 B |
| [motion](motion.md) | 245 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 400 ns | 2.37 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 28 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 19.00 us | 6.33 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 42 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 79 ns | 677 ns | 0 B | 0 B | 0 B |
