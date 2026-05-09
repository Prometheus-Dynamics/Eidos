# Eidos Metrics

Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.

See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.

| Crate | Bench Rows | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| [color](color.md) | 36 | 1280x720, 1920x1080, 640x480 | 872.03 us | 6.05 ms | 0 B | 0 B | 0 B |
| [contour](contour.md) | 6 | 1280x720, 1920x1080, 640x480 | 10.49 ms | 76.76 ms | 12.14 MiB | 0 B | 0 B |
| [filter](filter.md) | 573 | 1280x720, 1920x1080, 640x480 | 95.13 us | 1628.55 ms | 1.98 MiB | 0 B | 0 B |
| [geometry](geometry.md) | 144 | 1280x720, 1920x1080, 640x480 | 928.76 us | 41.62 ms | 0 B | 0 B | 0 B |
| [mask](mask.md) | 726 | 1280x720, 1920x1080, 640x480 | 5.76 us | 32068.38 ms | 7.91 MiB | 0 B | 0 B |
| [motion](motion.md) | 306 | 1280x720, 1920x1080, 640x480 | 1.17 us | 39.69 ms | 0 B | 0 B | 0 B |
