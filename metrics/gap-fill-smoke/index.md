# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 22 | 32x32 | 680 ns | 1.72 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 5 | 32x32 | 20 ns | 49.50 us | 0 B | 0 B | 0 B |
| [color](color.md) | 150 | 32x32 | 480 ns | 2.61 ms | 256.00 KiB | 0 B | 0 B |
| [contour](contour.md) | 13 | 32x32 | 660 ns | 36.68 us | 9.19 KiB | 0 B | 0 B |
| [detectors](detectors.md) | 21 | 32x32 | 30.95 us | 104.48 us | 0 B | 0 B | 0 B |
| [draw](draw.md) | 60 | 32x32 | 1.11 us | 33.18 us | 0 B | 0 B | 0 B |
| [filter](filter.md) | 191 | 32x32 | 510 ns | 253.01 us | 1.00 KiB | 0 B | 0 B |
| [geometry](geometry.md) | 48 | 32x32 | 640 ns | 20.54 us | 0 B | 0 B | 0 B |
| [mask](mask.md) | 244 | 32x32 | 290 ns | 117.16 us | 4.00 KiB | 0 B | 0 B |
| [motion](motion.md) | 102 | 32x32 | 300 ns | 21.79 us | 0 B | 0 B | 0 B |
| [sampling](sampling.md) | 3 | 32x32 | 19.35 us | 90.02 us | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 6 | 32x32 | 300 ns | 1.61 us | 0 B | 0 B | 0 B |
