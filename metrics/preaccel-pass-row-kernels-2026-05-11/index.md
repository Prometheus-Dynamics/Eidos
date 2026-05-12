# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [contour](contour.md) | 12 | camera_frame, gradient, random | 1920x1080 | 8.32 ms | 13.24 ms | 2.04 MiB | 0 B | 0 B |
| [draw](draw.md) | 18 | camera_frame, gradient, random | 1920x1080 | 118.79 us | 175.16 us | 0 B | 0 B | 0 B |
| [motion](motion.md) | 60 | camera_frame, gradient, random | 1920x1080 | 821.37 us | 5.22 ms | 0 B | 0 B | 0 B |
