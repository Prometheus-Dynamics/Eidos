# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 5 | 154.41 us | 0 | 13429.01 | 772.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 5 | 153.25 us | 0 | 13530.83 | 766.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 5 | 152.11 us | 0 | 13632.42 | 760.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 5 | 149.24 us | 0 | 13894.77 | 746.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 5 | 161.08 us | 0 | 12872.79 | 805.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 5 | 150.41 us | 0 | 13785.95 | 752.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 1.48 ms | 0 | 1396.39 | 7.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 1.52 ms | 0 | 1366.81 | 7.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.35 ms | 2 | 476.26 | 21.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.45 ms | 2 | 465.84 | 22.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.43 ms | 2 | 468.58 | 22.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.37 ms | 2 | 474.73 | 21.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.35 ms | 2 | 476.39 | 21.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.37 ms | 2 | 474.03 | 21.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.40 ms | 2 | 470.93 | 22.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.38 ms | 2 | 473.18 | 21.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.40 ms | 2 | 470.89 | 22.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.37 ms | 2 | 474.03 | 21.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.39 ms | 2 | 471.94 | 21.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.37 ms | 2 | 474.66 | 21.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 5 | 25.90 ms | 12 | 80.05 | 129.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 5 | 25.78 ms | 12 | 80.44 | 128.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 25.82 ms | 12 | 80.31 | 129.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 25.97 ms | 12 | 79.84 | 129.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 37.10 ms | 17 | 55.90 | 185.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 36.67 ms | 17 | 56.54 | 183.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.90 ms | 16 | 59.42 | 174.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.74 ms | 16 | 59.68 | 173.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 35.74 ms | 17 | 58.02 | 178.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.79 ms | 16 | 59.61 | 173.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | R8 | R8 | Native | n/a | 1920x1080 | 5 | 22.60 ms | 10 | 91.74 | 113.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | GREY | R8 | Native | n/a | 1920x1080 | 5 | 22.05 ms | 10 | 94.06 | 110.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 22.07 ms | 10 | 93.97 | 110.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 22.34 ms | 10 | 92.82 | 111.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 37.08 ms | 17 | 55.92 | 185.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 37.21 ms | 17 | 55.73 | 186.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 36.11 ms | 17 | 57.42 | 180.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 36.02 ms | 17 | 57.57 | 180.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 37.15 ms | 17 | 55.82 | 185.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 36.21 ms | 17 | 57.26 | 181.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | R8 | R8 | Native | n/a | 1920x1080 | 5 | 11.12 ms | 5 | 186.48 | 55.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | GREY | R8 | Native | n/a | 1920x1080 | 5 | 11.15 ms | 5 | 185.90 | 55.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 11.12 ms | 5 | 186.40 | 55.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 11.14 ms | 5 | 186.20 | 55.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.81 ms | 9 | 110.22 | 94.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.84 ms | 9 | 110.05 | 94.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.40 ms | 8 | 112.71 | 91.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.46 ms | 8 | 112.34 | 92.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.99 ms | 9 | 109.19 | 94.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.43 ms | 8 | 112.50 | 92.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | R8 | R8 | Native | n/a | 1920x1080 | 5 | 14.29 ms | 6 | 145.11 | 71.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | GREY | R8 | Native | n/a | 1920x1080 | 5 | 14.26 ms | 6 | 145.42 | 71.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 13.90 ms | 6 | 149.15 | 69.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 13.89 ms | 6 | 149.32 | 69.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.75 ms | 10 | 95.34 | 108.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.99 ms | 10 | 94.31 | 109.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.78 ms | 10 | 95.19 | 108.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.50 ms | 10 | 96.43 | 107.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.88 ms | 10 | 94.78 | 109.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.55 ms | 10 | 96.22 | 107.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | R8 | R8 | Native | n/a | 1920x1080 | 5 | 780 ns | 0 | 2658461.54 | 3.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | GREY | R8 | Native | n/a | 1920x1080 | 5 | 414 ns | 0 | 5008695.65 | 2.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 556 ns | 0 | 3729496.40 | 2.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 458 ns | 0 | 4527510.92 | 2.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 698 ns | 0 | 2970773.64 | 3.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 618 ns | 0 | 3355339.81 | 3.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 608 ns | 0 | 3410526.32 | 3.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 542 ns | 0 | 3825830.26 | 2.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 748 ns | 0 | 2772192.51 | 3.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 552 ns | 0 | 3756521.74 | 2.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | R8 | R8 | Native | n/a | 1920x1080 | 5 | 600 ns | 0 | 3456000.00 | 3.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | GREY | R8 | Native | n/a | 1920x1080 | 5 | 326 ns | 0 | 6360736.20 | 1.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 490 ns | 0 | 4231836.73 | 2.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 648 ns | 0 | 3200000.00 | 3.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 558 ns | 0 | 3716129.03 | 2.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 592 ns | 0 | 3502702.70 | 2.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 754 ns | 0 | 2750132.63 | 3.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 518 ns | 0 | 4003088.80 | 2.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 648 ns | 0 | 3200000.00 | 3.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 492 ns | 0 | 4214634.15 | 2.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | R8 | R8 | Native | n/a | 1920x1080 | 5 | 18.94 ms | 9 | 109.46 | 94.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | GREY | R8 | Native | n/a | 1920x1080 | 5 | 18.96 ms | 9 | 109.39 | 94.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 18.89 ms | 9 | 109.77 | 94.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 19.00 ms | 9 | 109.16 | 94.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.65 ms | 16 | 59.85 | 173.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.26 ms | 16 | 60.52 | 171.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 33.66 ms | 16 | 61.60 | 168.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 33.66 ms | 16 | 61.60 | 168.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.76 ms | 16 | 59.66 | 173.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 33.52 ms | 16 | 61.86 | 167.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | saturating motion trail heat-map accumulation | R8 | R8 | Native | n/a | 1920x1080 | 5 | 87.59 us | 0 | 23674.21 | 437.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | saturating motion trail heat-map accumulation | GREY | GREY | Native | n/a | 1920x1080 | 5 | 134.40 us | 0 | 15428.11 | 672.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | saturating heat-map decay | R8 | R8 | Native | n/a | 1920x1080 | 5 | 36.00 us | 0 | 57593.60 | 180.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | saturating heat-map decay | GREY | GREY | Native | n/a | 1920x1080 | 5 | 34.98 us | 0 | 59282.98 | 174.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 12.27 ms | 5 | 169.06 | 61.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 12.08 ms | 5 | 171.60 | 60.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 11.20 ms | 5 | 185.12 | 56.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 12.22 ms | 5 | 169.72 | 61.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 12.43 ms | 5 | 166.76 | 62.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 12.70 ms | 6 | 163.33 | 63.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | run-length connected motion-region extraction | R8 | R8 | Native | n/a | 1920x1080 | 5 | 21.34 ms | 10 | 97.19 | 106.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | run-length connected motion-region extraction | GREY | GREY | Native | n/a | 1920x1080 | 5 | 21.85 ms | 10 | 94.89 | 109.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
