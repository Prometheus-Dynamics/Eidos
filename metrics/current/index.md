# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 56 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 484 ns | 2.00 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 35 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 3 ns | 3.27 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 434 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 53.50 us | 18.51 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 147 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 352 ns | 11.52 ms | 4.46 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 56 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 129.48 us | 13.27 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 224 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 11.06 us | 17.90 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 546 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 37.49 us | 22.42 ms | 30.07 KiB | 0 B | 0 B |
| [frame](frame.md) | 21 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 36.90 us | 81.87 us | 0 B | 0 B | 0 B |
| [geometry](geometry.md) | 252 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 57.07 us | 9.00 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 756 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 26.84 us | 774.56 ms | 4.00 MiB | 0 B | 0 B |
| [motion](motion.md) | 245 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 276 ns | 3.42 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 28 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 19.04 us | 7.00 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 42 | camera_frame, dense, equal_rows, flat, gradient, random, sparse | 1920x1080 | 72 ns | 643 ns | 0 B | 0 B | 0 B |
