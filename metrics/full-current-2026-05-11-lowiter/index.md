# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 66 | camera_frame, gradient, random | 1920x1080 | 563 ns | 2.89 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 15 | camera_frame, gradient, random | 1920x1080 | 16 ns | 2.98 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 594 | camera_frame, gradient, random | 1920x1080 | 52.01 us | 24.75 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 57 | camera_frame, gradient, random | 1920x1080 | 460 ns | 14.29 ms | 3.96 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 63 | camera_frame, gradient, random | 1920x1080 | 3.07 ms | 86.57 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 180 | camera_frame, gradient, random | 1920x1080 | 12.55 us | 12.38 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 633 | camera_frame, gradient, random | 1920x1080 | 367.02 us | 28.06 ms | 3.96 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 144 | camera_frame, gradient, random | 1920x1080 | 51.36 us | 6.65 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 744 | camera_frame, gradient, random | 1920x1080 | 26.39 us | 4098.07 ms | 9.98 MiB | 0 B | 0 B |
| [motion](motion.md) | 306 | camera_frame, gradient, random | 1920x1080 | 506 ns | 13.65 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 9 | camera_frame, gradient, random | 1920x1080 | 19.32 us | 3.30 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 18 | camera_frame, gradient, random | 1920x1080 | 143 ns | 1.44 us | 0 B | 0 B | 0 B |
