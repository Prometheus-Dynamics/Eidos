# Eidos motion Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 3 | 148.59 us | 0 | 13954.71 | 445.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 3 | 148.28 us | 0 | 13984.83 | 444.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 3 | 146.78 us | 0 | 14126.78 | 440.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 3 | 151.37 us | 0 | 13699.06 | 454.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 3 | 166.52 us | 0 | 12452.41 | 499.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 3 | 181.63 us | 0 | 11416.30 | 544.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 1.43 ms | 0 | 1450.37 | 4.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 1.39 ms | 0 | 1488.48 | 4.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.19 ms | 1 | 649.70 | 9.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.18 ms | 1 | 651.14 | 9.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.19 ms | 1 | 650.32 | 9.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.17 ms | 1 | 653.76 | 9.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.26 ms | 1 | 636.14 | 9.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.39 ms | 1 | 612.25 | 10.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.27 ms | 1 | 634.08 | 9.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.27 ms | 1 | 634.35 | 9.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.20 ms | 1 | 647.73 | 9.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.22 ms | 1 | 644.34 | 9.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.29 ms | 1 | 630.82 | 9.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.22 ms | 1 | 644.64 | 9.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 3 | 150.60 us | 0 | 13768.47 | 451.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 3 | 118.78 us | 0 | 17457.78 | 356.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 81.28 us | 0 | 25511.50 | 243.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 869.13 us | 0 | 2385.84 | 2.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.85 ms | 1 | 726.67 | 8.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.84 ms | 1 | 730.71 | 8.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.81 ms | 1 | 738.35 | 8.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.83 ms | 1 | 731.84 | 8.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.93 ms | 1 | 708.86 | 8.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.86 ms | 1 | 725.01 | 8.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_difference | low/high threshold luma hysteresis motion mask | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1.02 ms | 0 | 2036.50 | 3.05 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_difference | low/high threshold luma hysteresis motion mask | GREY | R8 | Native | n/a | 1920x1080 | 3 | 1.04 ms | 0 | 1993.80 | 3.12 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_difference | low/high threshold luma hysteresis motion mask | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 1.06 ms | 0 | 1959.99 | 3.17 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_difference | low/high threshold luma hysteresis motion mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.50 ms | 1 | 830.95 | 7.49 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_difference | low/high threshold luma hysteresis motion mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.04 ms | 2 | 411.44 | 15.12 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_difference | low/high threshold luma hysteresis motion mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.07 ms | 2 | 408.60 | 15.22 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_difference | low/high threshold luma hysteresis motion mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.06 ms | 2 | 409.85 | 15.18 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_difference | low/high threshold luma hysteresis motion mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.06 ms | 2 | 410.20 | 15.17 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_difference | low/high threshold luma hysteresis motion mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.08 ms | 2 | 408.00 | 15.25 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_difference | low/high threshold luma hysteresis motion mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.06 ms | 2 | 409.81 | 15.18 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_average_background | exponential running-average background model | R8 | R8 | Native | n/a | 1920x1080 | 3 | 3.79 ms | 1 | 546.74 | 11.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_average_background | exponential running-average background model | GREY | R8 | Native | n/a | 1920x1080 | 3 | 3.88 ms | 1 | 534.77 | 11.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_average_background | exponential running-average background model | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 3.88 ms | 1 | 534.58 | 11.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_average_background | exponential running-average background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 3.82 ms | 1 | 542.44 | 11.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_average_background | exponential running-average background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.97 ms | 3 | 260.23 | 23.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_average_background | exponential running-average background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.78 ms | 3 | 266.51 | 23.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_average_background | exponential running-average background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 8.25 ms | 3 | 251.47 | 24.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_average_background | exponential running-average background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 8.53 ms | 4 | 243.23 | 25.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_average_background | exponential running-average background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.21 ms | 4 | 225.04 | 27.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_average_background | exponential running-average background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 8.59 ms | 4 | 241.30 | 25.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_variance_background | running mean/variance sigma-gated background model | R8 | R8 | Native | n/a | 1920x1080 | 3 | 4.86 ms | 2 | 426.95 | 14.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_variance_background | running mean/variance sigma-gated background model | GREY | R8 | Native | n/a | 1920x1080 | 3 | 5.12 ms | 2 | 404.80 | 15.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_variance_background | running mean/variance sigma-gated background model | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 4.82 ms | 2 | 430.03 | 14.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_variance_background | running mean/variance sigma-gated background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 4.40 ms | 2 | 471.24 | 13.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_variance_background | running mean/variance sigma-gated background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.46 ms | 4 | 219.09 | 28.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_variance_background | running mean/variance sigma-gated background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.30 ms | 4 | 222.85 | 27.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_variance_background | running mean/variance sigma-gated background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.16 ms | 4 | 226.40 | 27.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_variance_background | running mean/variance sigma-gated background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.06 ms | 4 | 228.98 | 27.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_variance_background | running mean/variance sigma-gated background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.76 ms | 4 | 212.54 | 29.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | running_variance_background | running mean/variance sigma-gated background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.06 ms | 4 | 228.94 | 27.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sparse_lucas_kanade | sparse Lucas-Kanade planning | R8 | R8 | Native | n/a | 1920x1080 | 3 | 946 ns | 0 | 2191966.17 | 2.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sparse_lucas_kanade | sparse Lucas-Kanade planning | GREY | R8 | Native | n/a | 1920x1080 | 3 | 1.07 us | 0 | 1932525.63 | 3.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sparse_lucas_kanade | sparse Lucas-Kanade planning | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 846 ns | 0 | 2451063.83 | 2.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sparse_lucas_kanade | sparse Lucas-Kanade planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 780 ns | 0 | 2658461.54 | 2.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sparse_lucas_kanade | sparse Lucas-Kanade planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 833 ns | 0 | 2489315.73 | 2.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sparse_lucas_kanade | sparse Lucas-Kanade planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 990 ns | 0 | 2094545.45 | 2.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sparse_lucas_kanade | sparse Lucas-Kanade planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.23 us | 0 | 1681751.82 | 3.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sparse_lucas_kanade | sparse Lucas-Kanade planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 966 ns | 0 | 2146583.85 | 2.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sparse_lucas_kanade | sparse Lucas-Kanade planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.49 us | 0 | 1395423.96 | 4.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sparse_lucas_kanade | sparse Lucas-Kanade planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.30 us | 0 | 1595076.92 | 3.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | dense_block_matching | dense block-matching planning | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1.26 us | 0 | 1641805.23 | 3.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | dense_block_matching | dense block-matching planning | GREY | R8 | Native | n/a | 1920x1080 | 3 | 506 ns | 0 | 4098023.72 | 1.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | dense_block_matching | dense block-matching planning | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 860 ns | 0 | 2411162.79 | 2.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | dense_block_matching | dense block-matching planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.13 us | 0 | 1830185.35 | 3.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | dense_block_matching | dense block-matching planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.23 us | 0 | 1681751.82 | 3.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | dense_block_matching | dense block-matching planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 840 ns | 0 | 2468571.43 | 2.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | dense_block_matching | dense block-matching planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 943 ns | 0 | 2198939.55 | 2.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | dense_block_matching | dense block-matching planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.08 us | 0 | 1920000.00 | 3.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | dense_block_matching | dense block-matching planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.21 us | 0 | 1709480.63 | 3.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | dense_block_matching | dense block-matching planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.58 us | 0 | 1312405.06 | 4.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 3 | 183.41 us | 0 | 11305.69 | 550.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 3 | 165.90 us | 0 | 12498.95 | 497.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 179.83 us | 0 | 11530.95 | 539.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 920.09 us | 0 | 2253.70 | 2.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 4.00 ms | 1 | 518.37 | 12.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 4.01 ms | 1 | 516.73 | 12.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 3.25 ms | 1 | 638.21 | 9.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 3.11 ms | 1 | 667.68 | 9.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 4.11 ms | 1 | 505.07 | 12.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.78 ms | 1 | 746.61 | 8.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | trail_motion | saturating motion trail heat-map accumulation | R8 | R8 | Native | n/a | 1920x1080 | 3 | 80.80 us | 0 | 25664.32 | 242.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | trail_motion | saturating motion trail heat-map accumulation | GREY | GREY | Native | n/a | 1920x1080 | 3 | 90.17 us | 0 | 22995.54 | 270.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | heat_map_fade | saturating heat-map decay | R8 | R8 | Native | n/a | 1920x1080 | 3 | 43.63 us | 0 | 47522.57 | 130.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | heat_map_fade | saturating heat-map decay | GREY | GREY | Native | n/a | 1920x1080 | 3 | 32.03 us | 0 | 64733.24 | 96.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | highlight_motion | packed-frame mask highlight | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 11.21 ms | 5 | 184.93 | 33.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | highlight_motion | packed-frame mask highlight | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 11.20 ms | 5 | 185.14 | 33.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | highlight_motion | packed-frame mask highlight | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 11.04 ms | 5 | 187.74 | 33.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | highlight_motion | packed-frame mask highlight | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 11.16 ms | 5 | 185.87 | 33.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | highlight_motion | packed-frame mask highlight | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 11.14 ms | 5 | 186.15 | 33.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | highlight_motion | packed-frame mask highlight | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 13.65 ms | 6 | 151.86 | 40.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | extract_regions | run-length connected motion-region extraction | R8 | R8 | Native | n/a | 1920x1080 | 3 | 750.47 us | 0 | 2763.07 | 2.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | extract_regions | run-length connected motion-region extraction | GREY | GREY | Native | n/a | 1920x1080 | 3 | 803.73 us | 0 | 2579.96 | 2.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 3 | 155.69 us | 0 | 13318.95 | 467.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 3 | 147.66 us | 0 | 14043.55 | 442.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 3 | 150.77 us | 0 | 13753.58 | 452.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 3 | 156.29 us | 0 | 13267.22 | 468.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 3 | 150.09 us | 0 | 13815.25 | 450.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 3 | 150.03 us | 0 | 13821.70 | 450.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 1.35 ms | 0 | 1538.87 | 4.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 1.40 ms | 0 | 1483.30 | 4.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.20 ms | 1 | 647.66 | 9.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.23 ms | 1 | 642.40 | 9.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.19 ms | 1 | 650.03 | 9.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.20 ms | 1 | 648.25 | 9.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.32 ms | 1 | 623.81 | 9.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.28 ms | 1 | 632.31 | 9.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.29 ms | 1 | 630.47 | 9.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.30 ms | 1 | 628.33 | 9.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.23 ms | 1 | 642.63 | 9.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.23 ms | 1 | 642.42 | 9.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.25 ms | 1 | 637.20 | 9.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.36 ms | 1 | 616.57 | 10.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 3 | 99.75 us | 0 | 20788.39 | 299.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 3 | 79.78 us | 0 | 25990.17 | 239.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 133.31 us | 0 | 15554.61 | 399.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 884.81 us | 0 | 2343.55 | 2.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.90 ms | 1 | 715.25 | 8.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.84 ms | 1 | 730.68 | 8.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.78 ms | 1 | 746.56 | 8.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.77 ms | 1 | 749.03 | 8.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.86 ms | 1 | 726.09 | 8.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.84 ms | 1 | 729.94 | 8.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_difference | low/high threshold luma hysteresis motion mask | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1.03 ms | 0 | 2022.56 | 3.08 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_difference | low/high threshold luma hysteresis motion mask | GREY | R8 | Native | n/a | 1920x1080 | 3 | 1.04 ms | 0 | 2000.41 | 3.11 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_difference | low/high threshold luma hysteresis motion mask | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 1.06 ms | 0 | 1960.12 | 3.17 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_difference | low/high threshold luma hysteresis motion mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.48 ms | 1 | 835.22 | 7.45 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_difference | low/high threshold luma hysteresis motion mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.09 ms | 2 | 407.43 | 15.27 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_difference | low/high threshold luma hysteresis motion mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.10 ms | 2 | 406.86 | 15.29 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_difference | low/high threshold luma hysteresis motion mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.06 ms | 2 | 409.41 | 15.19 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_difference | low/high threshold luma hysteresis motion mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.14 ms | 2 | 403.32 | 15.42 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_difference | low/high threshold luma hysteresis motion mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.07 ms | 2 | 408.65 | 15.22 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_difference | low/high threshold luma hysteresis motion mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.08 ms | 2 | 408.12 | 15.24 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_average_background | exponential running-average background model | R8 | R8 | Native | n/a | 1920x1080 | 3 | 3.76 ms | 1 | 551.02 | 11.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_average_background | exponential running-average background model | GREY | R8 | Native | n/a | 1920x1080 | 3 | 3.76 ms | 1 | 551.98 | 11.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_average_background | exponential running-average background model | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 3.84 ms | 1 | 539.86 | 11.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_average_background | exponential running-average background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 3.98 ms | 1 | 520.37 | 11.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_average_background | exponential running-average background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.98 ms | 3 | 259.91 | 23.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_average_background | exponential running-average background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.68 ms | 3 | 269.95 | 23.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_average_background | exponential running-average background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.53 ms | 3 | 275.25 | 22.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_average_background | exponential running-average background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.52 ms | 3 | 275.79 | 22.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_average_background | exponential running-average background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.95 ms | 3 | 260.70 | 23.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_average_background | exponential running-average background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.85 ms | 3 | 264.13 | 23.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_variance_background | running mean/variance sigma-gated background model | R8 | R8 | Native | n/a | 1920x1080 | 3 | 4.40 ms | 2 | 471.55 | 13.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_variance_background | running mean/variance sigma-gated background model | GREY | R8 | Native | n/a | 1920x1080 | 3 | 4.38 ms | 2 | 473.16 | 13.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_variance_background | running mean/variance sigma-gated background model | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 4.49 ms | 2 | 462.17 | 13.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_variance_background | running mean/variance sigma-gated background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 4.51 ms | 2 | 460.27 | 13.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_variance_background | running mean/variance sigma-gated background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.24 ms | 4 | 224.33 | 27.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_variance_background | running mean/variance sigma-gated background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.26 ms | 4 | 223.88 | 27.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_variance_background | running mean/variance sigma-gated background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 8.94 ms | 4 | 231.83 | 26.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_variance_background | running mean/variance sigma-gated background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 8.93 ms | 4 | 232.11 | 26.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_variance_background | running mean/variance sigma-gated background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.47 ms | 4 | 219.00 | 28.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | running_variance_background | running mean/variance sigma-gated background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.22 ms | 4 | 225.02 | 27.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sparse_lucas_kanade | sparse Lucas-Kanade planning | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1.30 us | 0 | 1600000.00 | 3.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sparse_lucas_kanade | sparse Lucas-Kanade planning | GREY | R8 | Native | n/a | 1920x1080 | 3 | 1.66 us | 0 | 1249156.63 | 4.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sparse_lucas_kanade | sparse Lucas-Kanade planning | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 736 ns | 0 | 2817391.30 | 2.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sparse_lucas_kanade | sparse Lucas-Kanade planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.87 us | 0 | 1108877.01 | 5.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sparse_lucas_kanade | sparse Lucas-Kanade planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.46 us | 0 | 1424175.82 | 4.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sparse_lucas_kanade | sparse Lucas-Kanade planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.30 us | 0 | 1595076.92 | 3.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sparse_lucas_kanade | sparse Lucas-Kanade planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.45 us | 0 | 1430068.97 | 4.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sparse_lucas_kanade | sparse Lucas-Kanade planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.69 us | 0 | 1229893.24 | 5.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sparse_lucas_kanade | sparse Lucas-Kanade planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.55 us | 0 | 1341267.79 | 4.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sparse_lucas_kanade | sparse Lucas-Kanade planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.43 us | 0 | 1454137.45 | 4.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | dense_block_matching | dense block-matching planning | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1.46 us | 0 | 1420273.97 | 4.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | dense_block_matching | dense block-matching planning | GREY | R8 | Native | n/a | 1920x1080 | 3 | 1.68 us | 0 | 1234285.71 | 5.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | dense_block_matching | dense block-matching planning | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 596 ns | 0 | 3479194.63 | 1.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | dense_block_matching | dense block-matching planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.43 us | 0 | 1454137.45 | 4.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | dense_block_matching | dense block-matching planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.53 us | 0 | 1358846.66 | 4.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | dense_block_matching | dense block-matching planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.35 us | 0 | 1536000.00 | 4.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | dense_block_matching | dense block-matching planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.68 us | 0 | 1234285.71 | 5.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | dense_block_matching | dense block-matching planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.59 us | 0 | 1307440.10 | 4.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | dense_block_matching | dense block-matching planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.67 us | 0 | 1244657.86 | 5.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | dense_block_matching | dense block-matching planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.47 us | 0 | 1414461.12 | 4.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 3 | 159.50 us | 0 | 13001.03 | 478.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 3 | 172.21 us | 0 | 12041.46 | 516.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 160.04 us | 0 | 12956.84 | 480.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 927.22 us | 0 | 2236.37 | 2.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 3.99 ms | 1 | 519.11 | 11.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 3.99 ms | 1 | 520.09 | 11.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 3.12 ms | 1 | 664.17 | 9.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 3.12 ms | 1 | 665.13 | 9.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 4.02 ms | 1 | 516.29 | 12.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.76 ms | 1 | 752.27 | 8.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | trail_motion | saturating motion trail heat-map accumulation | R8 | R8 | Native | n/a | 1920x1080 | 3 | 83.05 us | 0 | 24966.89 | 249.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | trail_motion | saturating motion trail heat-map accumulation | GREY | GREY | Native | n/a | 1920x1080 | 3 | 80.58 us | 0 | 25734.39 | 241.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | heat_map_fade | saturating heat-map decay | R8 | R8 | Native | n/a | 1920x1080 | 3 | 30.83 us | 0 | 67265.71 | 92.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | heat_map_fade | saturating heat-map decay | GREY | GREY | Native | n/a | 1920x1080 | 3 | 29.30 us | 0 | 70771.33 | 87.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | highlight_motion | packed-frame mask highlight | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 11.19 ms | 5 | 185.25 | 33.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | highlight_motion | packed-frame mask highlight | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 11.06 ms | 5 | 187.48 | 33.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | highlight_motion | packed-frame mask highlight | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 11.07 ms | 5 | 187.28 | 33.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | highlight_motion | packed-frame mask highlight | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 10.94 ms | 5 | 189.49 | 32.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | highlight_motion | packed-frame mask highlight | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 13.19 ms | 6 | 157.21 | 39.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | highlight_motion | packed-frame mask highlight | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 11.45 ms | 5 | 181.08 | 34.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | extract_regions | run-length connected motion-region extraction | R8 | R8 | Native | n/a | 1920x1080 | 3 | 918.30 us | 0 | 2258.08 | 2.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | extract_regions | run-length connected motion-region extraction | GREY | GREY | Native | n/a | 1920x1080 | 3 | 872.50 us | 0 | 2376.62 | 2.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 3 | 149.41 us | 0 | 13878.12 | 448.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 3 | 150.84 us | 0 | 13746.56 | 452.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 3 | 153.41 us | 0 | 13516.54 | 460.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 3 | 156.93 us | 0 | 13213.70 | 470.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 3 | 152.58 us | 0 | 13590.43 | 457.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 3 | 157.03 us | 0 | 13205.54 | 471.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 1.37 ms | 0 | 1518.91 | 4.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 1.37 ms | 0 | 1513.51 | 4.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.23 ms | 1 | 642.09 | 9.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.39 ms | 1 | 612.01 | 10.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.47 ms | 1 | 597.41 | 10.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.28 ms | 1 | 631.75 | 9.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.34 ms | 1 | 621.31 | 10.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.30 ms | 1 | 628.11 | 9.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.50 ms | 1 | 591.75 | 10.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.45 ms | 1 | 600.18 | 10.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.26 ms | 1 | 635.95 | 9.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.24 ms | 1 | 639.90 | 9.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.25 ms | 1 | 637.33 | 9.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 3 | 3.32 ms | 1 | 624.12 | 9.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 3 | 121.36 us | 0 | 17086.64 | 364.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 3 | 114.96 us | 0 | 18037.42 | 344.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 79.83 us | 0 | 25975.85 | 239.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 858.89 us | 0 | 2414.28 | 2.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.86 ms | 1 | 724.13 | 8.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.89 ms | 1 | 716.94 | 8.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.85 ms | 1 | 727.74 | 8.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.80 ms | 1 | 739.71 | 8.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.83 ms | 1 | 733.97 | 8.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.95 ms | 1 | 703.96 | 8.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_difference | low/high threshold luma hysteresis motion mask | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1.07 ms | 0 | 1929.44 | 3.22 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_difference | low/high threshold luma hysteresis motion mask | GREY | R8 | Native | n/a | 1920x1080 | 3 | 1.04 ms | 0 | 1992.20 | 3.12 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_difference | low/high threshold luma hysteresis motion mask | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 1.02 ms | 0 | 2027.17 | 3.07 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_difference | low/high threshold luma hysteresis motion mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.43 ms | 1 | 854.90 | 7.28 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_difference | low/high threshold luma hysteresis motion mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.13 ms | 2 | 404.23 | 15.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_difference | low/high threshold luma hysteresis motion mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.19 ms | 2 | 399.24 | 15.58 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_difference | low/high threshold luma hysteresis motion mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.23 ms | 2 | 396.27 | 15.70 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_difference | low/high threshold luma hysteresis motion mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.10 ms | 2 | 406.83 | 15.29 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_difference | low/high threshold luma hysteresis motion mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.08 ms | 2 | 408.25 | 15.24 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_difference | low/high threshold luma hysteresis motion mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 5.14 ms | 2 | 403.37 | 15.42 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_average_background | exponential running-average background model | R8 | R8 | Native | n/a | 1920x1080 | 3 | 3.75 ms | 1 | 552.35 | 11.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_average_background | exponential running-average background model | GREY | R8 | Native | n/a | 1920x1080 | 3 | 3.75 ms | 1 | 552.30 | 11.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_average_background | exponential running-average background model | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 3.79 ms | 1 | 546.41 | 11.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_average_background | exponential running-average background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 3.84 ms | 1 | 539.57 | 11.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_average_background | exponential running-average background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.86 ms | 3 | 263.66 | 23.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_average_background | exponential running-average background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.92 ms | 3 | 261.76 | 23.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_average_background | exponential running-average background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.54 ms | 3 | 274.87 | 22.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_average_background | exponential running-average background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.79 ms | 3 | 266.35 | 23.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_average_background | exponential running-average background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.68 ms | 3 | 270.10 | 23.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_average_background | exponential running-average background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 7.52 ms | 3 | 275.57 | 22.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_variance_background | running mean/variance sigma-gated background model | R8 | R8 | Native | n/a | 1920x1080 | 3 | 4.57 ms | 2 | 453.94 | 13.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_variance_background | running mean/variance sigma-gated background model | GREY | R8 | Native | n/a | 1920x1080 | 3 | 4.46 ms | 2 | 465.38 | 13.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_variance_background | running mean/variance sigma-gated background model | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 4.45 ms | 2 | 465.94 | 13.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_variance_background | running mean/variance sigma-gated background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 4.63 ms | 2 | 448.06 | 13.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_variance_background | running mean/variance sigma-gated background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.25 ms | 4 | 224.07 | 27.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_variance_background | running mean/variance sigma-gated background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.32 ms | 4 | 222.60 | 27.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_variance_background | running mean/variance sigma-gated background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.05 ms | 4 | 229.12 | 27.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_variance_background | running mean/variance sigma-gated background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 8.98 ms | 4 | 230.83 | 26.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_variance_background | running mean/variance sigma-gated background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 9.62 ms | 4 | 215.61 | 28.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | running_variance_background | running mean/variance sigma-gated background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 8.97 ms | 4 | 231.09 | 26.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sparse_lucas_kanade | sparse Lucas-Kanade planning | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1.42 us | 0 | 1464406.78 | 4.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sparse_lucas_kanade | sparse Lucas-Kanade planning | GREY | R8 | Native | n/a | 1920x1080 | 3 | 1.37 us | 0 | 1518008.78 | 4.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sparse_lucas_kanade | sparse Lucas-Kanade planning | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 796 ns | 0 | 2605025.13 | 2.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sparse_lucas_kanade | sparse Lucas-Kanade planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.50 us | 0 | 1386096.26 | 4.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sparse_lucas_kanade | sparse Lucas-Kanade planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.21 us | 0 | 1719402.99 | 3.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sparse_lucas_kanade | sparse Lucas-Kanade planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.56 us | 0 | 1331791.91 | 4.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sparse_lucas_kanade | sparse Lucas-Kanade planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.28 us | 0 | 1616212.00 | 3.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sparse_lucas_kanade | sparse Lucas-Kanade planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.55 us | 0 | 1337806.45 | 4.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sparse_lucas_kanade | sparse Lucas-Kanade planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.08 us | 0 | 996923.08 | 6.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sparse_lucas_kanade | sparse Lucas-Kanade planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.11 us | 0 | 984148.08 | 6.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | dense_block_matching | dense block-matching planning | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1.16 us | 0 | 1782975.06 | 3.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | dense_block_matching | dense block-matching planning | GREY | R8 | Native | n/a | 1920x1080 | 3 | 1.43 us | 0 | 1447034.19 | 4.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | dense_block_matching | dense block-matching planning | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 763 ns | 0 | 2717693.32 | 2.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | dense_block_matching | dense block-matching planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.17 us | 0 | 1767774.94 | 3.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | dense_block_matching | dense block-matching planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.78 us | 0 | 1164943.82 | 5.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | dense_block_matching | dense block-matching planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.25 us | 0 | 1658880.00 | 3.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | dense_block_matching | dense block-matching planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.24 us | 0 | 1677669.90 | 3.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | dense_block_matching | dense block-matching planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.17 us | 0 | 1767774.94 | 3.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | dense_block_matching | dense block-matching planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.30 us | 0 | 1595076.92 | 3.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | dense_block_matching | dense block-matching planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1.51 us | 0 | 1376892.43 | 4.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 3 | 163.19 us | 0 | 12707.05 | 489.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 3 | 161.66 us | 0 | 12826.52 | 485.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 168.86 us | 0 | 12279.85 | 506.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 920.05 us | 0 | 2253.78 | 2.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 4.05 ms | 1 | 511.58 | 12.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 4.01 ms | 1 | 517.52 | 12.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 3.14 ms | 1 | 660.37 | 9.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 3.16 ms | 1 | 656.85 | 9.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 4.01 ms | 1 | 517.69 | 12.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.83 ms | 1 | 732.80 | 8.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | trail_motion | saturating motion trail heat-map accumulation | R8 | R8 | Native | n/a | 1920x1080 | 3 | 81.09 us | 0 | 25570.33 | 243.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | trail_motion | saturating motion trail heat-map accumulation | GREY | GREY | Native | n/a | 1920x1080 | 3 | 80.68 us | 0 | 25701.22 | 242.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | heat_map_fade | saturating heat-map decay | R8 | R8 | Native | n/a | 1920x1080 | 3 | 29.57 us | 0 | 70125.13 | 88.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | heat_map_fade | saturating heat-map decay | GREY | GREY | Native | n/a | 1920x1080 | 3 | 32.05 us | 0 | 64704.96 | 96.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | highlight_motion | packed-frame mask highlight | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 11.12 ms | 5 | 186.51 | 33.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | highlight_motion | packed-frame mask highlight | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 11.05 ms | 5 | 187.67 | 33.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | highlight_motion | packed-frame mask highlight | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 11.10 ms | 5 | 186.84 | 33.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | highlight_motion | packed-frame mask highlight | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 11.18 ms | 5 | 185.43 | 33.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | highlight_motion | packed-frame mask highlight | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 13.23 ms | 6 | 156.71 | 39.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | highlight_motion | packed-frame mask highlight | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 11.69 ms | 5 | 177.35 | 35.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | extract_regions | run-length connected motion-region extraction | R8 | R8 | Native | n/a | 1920x1080 | 3 | 470.17 us | 0 | 4410.36 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | extract_regions | run-length connected motion-region extraction | GREY | GREY | Native | n/a | 1920x1080 | 3 | 466.78 us | 0 | 4442.36 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
