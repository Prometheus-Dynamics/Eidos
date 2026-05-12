# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 22 | 1920x1080 | 438 ns | 1.22 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 5 | 1920x1080 | 0 ns | 3.08 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 198 | 1920x1080 | 42.51 us | 9.10 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 19 | 1920x1080 | 328 ns | 10.57 ms | 3.96 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 21 | 1920x1080 | 3.14 ms | 16.01 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 60 | 1920x1080 | 12.29 us | 24.12 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 211 | 1920x1080 | 555.25 us | 23.45 ms | 3.96 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 48 | 1920x1080 | 40.86 us | 6.38 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 248 | 1920x1080 | 24.62 us | 1094.34 ms | 7.91 MiB | 0 B | 0 B |
| [motion](motion.md) | 102 | 1920x1080 | 245 ns | 22.88 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 3 | 1920x1080 | 19.05 us | 1.59 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 6 | 1920x1080 | 23 ns | 491 ns | 0 B | 0 B | 0 B |
