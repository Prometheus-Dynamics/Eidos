# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 22 | 1920x1080 | 544 ns | 1.53 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 5 | 1920x1080 | 2 ns | 3.12 ms | 0 B | 0 B | 0 B |
| [color](color.md) | 198 | 1920x1080 | 54.43 us | 9.02 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 19 | 1920x1080 | 386 ns | 12.08 ms | 4.20 MiB | 0 B | 0 B |
| [detectors](detectors.md) | 21 | 1920x1080 | 3.20 ms | 16.29 ms | 0 B | 0 B | 0 B |
| [draw](draw.md) | 60 | 1920x1080 | 12.49 us | 29.43 ms | 0 B | 0 B | 0 B |
| [filter](filter.md) | 211 | 1920x1080 | 555.01 us | 70.20 ms | 3.96 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 48 | 1920x1080 | 53.03 us | 6.77 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 248 | 1920x1080 | 26.62 us | 1098.51 ms | 7.91 MiB | 0 B | 0 B |
| [motion](motion.md) | 102 | 1920x1080 | 420 ns | 23.49 ms | 5.66 KiB | 0 B | 0 B |
| [sampling](sampling.md) | 3 | 1920x1080 | 19.95 us | 2.00 ms | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 6 | 1920x1080 | 54 ns | 687 ns | 0 B | 0 B | 0 B |
