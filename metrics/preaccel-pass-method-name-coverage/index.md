# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [aruco](aruco.md) | 22 | 32x32 | 700 ns | 2.08 us | 0 B | 0 B | 0 B |
| [calibration](calibration.md) | 5 | 32x32 | 40 ns | 53.26 us | 0 B | 0 B | 0 B |
| [detectors](detectors.md) | 21 | 32x32 | 3.89 us | 33.68 us | 0 B | 0 B | 0 B |
| [draw](draw.md) | 60 | 32x32 | 1.07 us | 42.93 us | 0 B | 0 B | 0 B |
| [sampling](sampling.md) | 3 | 32x32 | 19.90 us | 92.25 us | 0 B | 0 B | 0 B |
| [temporal](temporal.md) | 6 | 32x32 | 390 ns | 4.90 us | 0 B | 0 B | 0 B |
