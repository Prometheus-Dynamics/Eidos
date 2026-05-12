# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 66 | camera_frame, gradient, random | 1920x1080 | 511 ns | 1.95 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 15 | camera_frame, gradient, random | 1920x1080 | 2 ns | 3.08 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 594 | camera_frame, gradient, random | 1920x1080 | 48.03 us | 25.57 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 57 | camera_frame, gradient, random | 1920x1080 | 336 ns | 11.09 ms | 2.04 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 63 | camera_frame, gradient, random | 1920x1080 | 2.79 ms | 84.88 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 180 | camera_frame, gradient, random | 1920x1080 | 12.30 us | 13.41 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 633 | camera_frame, gradient, random | 1920x1080 | 379.80 us | 25.19 ms | 75.25 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 144 | camera_frame, gradient, random | 1920x1080 | 47.21 us | 7.51 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 744 | camera_frame, gradient, random | 1920x1080 | 25.54 us | 2954.62 ms | 7.91 MiB | 0 B | 0 B |
| [motion](motion.md) | 306 | camera_frame, gradient, random | 1920x1080 | 298 ns | 13.89 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 9 | camera_frame, gradient, random | 1920x1080 | 19.04 us | 1.68 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 18 | camera_frame, gradient, random | 1920x1080 | 36 ns | 801 ns | 0 B | 0 B | 0 B |
