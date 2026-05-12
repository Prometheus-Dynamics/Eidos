# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 22 | 1920x1080 | 489 ns | 2.03 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 5 | 1920x1080 | 3 ns | 3.14 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 198 | 1920x1080 | 67.24 us | 10.14 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 19 | 1920x1080 | 420 ns | 11.30 ms | 4.20 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 21 | 1920x1080 | 3.14 ms | 16.48 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 60 | 1920x1080 | 13.04 us | 25.49 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 211 | 1920x1080 | 564.21 us | 74.06 ms | 3.96 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 48 | 1920x1080 | 54.50 us | 7.71 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 248 | 1920x1080 | 37.31 us | 1077.99 ms | 7.91 MiB | 0 B | 0 B |
| [motion](motion.md) | 102 | 1920x1080 | 504 ns | 23.61 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 3 | 1920x1080 | 19.35 us | 190.84 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 6 | 1920x1080 | 73 ns | 648 ns | 0 B | 0 B | 0 B |
