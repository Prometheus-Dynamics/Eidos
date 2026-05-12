# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [contour](contour.md) | 6 | camera_frame, gradient, random | 1920x1080 | 6.37 ms | 11.29 ms | 2.04 MiB | 0 B | 0 B |
