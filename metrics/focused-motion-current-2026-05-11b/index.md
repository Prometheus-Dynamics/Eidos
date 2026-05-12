# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| [motion](motion.md) | 90 | camera_frame, gradient, random | 1920x1080 | 145.69 us | 4.07 ms | 0 B | 0 B | 0 B |
