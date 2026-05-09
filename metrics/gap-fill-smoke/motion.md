# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 32x32 | 1 | 1.79 us | 1 | 572.07 | 1.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 32x32 | 1 | 1.14 us | 1 | 898.25 | 1.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 32x32 | 1 | 1.16 us | 1 | 882.76 | 1.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 32x32 | 1 | 1.04 us | 1 | 984.62 | 1.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 32x32 | 1 | 1.24 us | 1 | 825.81 | 1.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 32x32 | 1 | 1.13 us | 1 | 906.19 | 1.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.01 us | 1 | 509.45 | 2.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 1.82 us | 1 | 562.64 | 1.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.33 us | 3 | 307.51 | 3.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.20 us | 3 | 319.90 | 3.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.62 us | 3 | 282.87 | 3.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.62 us | 3 | 282.87 | 3.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.28 us | 3 | 312.20 | 3.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.20 us | 3 | 320.00 | 3.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.23 us | 3 | 317.03 | 3.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.07 us | 2 | 333.55 | 3.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.24 us | 3 | 316.05 | 3.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.54 us | 3 | 289.27 | 3.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.69 us | 3 | 277.51 | 3.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 3.56 us | 3 | 287.64 | 3.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 32x32 | 1 | 13.26 us | 12 | 77.22 | 13.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 32x32 | 1 | 12.76 us | 12 | 80.24 | 12.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 32x32 | 1 | 12.86 us | 12 | 79.63 | 12.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 13.04 us | 12 | 78.53 | 13.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 19.06 us | 18 | 53.73 | 19.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 18.72 us | 18 | 54.70 | 18.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 18.62 us | 18 | 54.99 | 18.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 18.40 us | 17 | 55.65 | 18.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 18.87 us | 18 | 54.27 | 18.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 18.61 us | 18 | 55.02 | 18.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | R8 | R8 | Native | n/a | 32x32 | 1 | 12.77 us | 12 | 80.19 | 12.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | GREY | R8 | Native | n/a | 32x32 | 1 | 12.03 us | 11 | 85.11 | 12.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | NV12 | R8 | Native | n/a | 32x32 | 1 | 12.17 us | 11 | 84.14 | 12.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 12.23 us | 11 | 83.73 | 12.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 19.32 us | 18 | 53.00 | 19.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 19.18 us | 18 | 53.39 | 19.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 18.85 us | 18 | 54.32 | 18.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 18.80 us | 18 | 54.47 | 18.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 19.32 us | 18 | 53.00 | 19.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 18.89 us | 18 | 54.21 | 18.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | R8 | R8 | Native | n/a | 32x32 | 1 | 6.45 us | 6 | 158.76 | 6.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | GREY | R8 | Native | n/a | 32x32 | 1 | 5.93 us | 5 | 172.68 | 5.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | NV12 | R8 | Native | n/a | 32x32 | 1 | 6.14 us | 5 | 166.78 | 6.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 6.07 us | 5 | 168.70 | 6.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.78 us | 9 | 104.70 | 9.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.53 us | 9 | 107.45 | 9.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.41 us | 9 | 108.82 | 9.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.29 us | 9 | 110.23 | 9.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 11.61 us | 11 | 88.20 | 11.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.48 us | 9 | 108.02 | 9.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | R8 | R8 | Native | n/a | 32x32 | 1 | 6.56 us | 6 | 156.10 | 6.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | GREY | R8 | Native | n/a | 32x32 | 1 | 6.07 us | 5 | 168.70 | 6.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | NV12 | R8 | Native | n/a | 32x32 | 1 | 6.13 us | 5 | 167.05 | 6.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 6.32 us | 6 | 162.03 | 6.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.81 us | 9 | 104.38 | 9.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.67 us | 9 | 105.89 | 9.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.53 us | 9 | 107.45 | 9.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.42 us | 9 | 108.69 | 9.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 11.24 us | 10 | 91.10 | 11.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.34 us | 9 | 109.64 | 9.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | R8 | R8 | Native | n/a | 32x32 | 1 | 650 ns | 0 | 1575.38 | 650 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | GREY | R8 | Native | n/a | 32x32 | 1 | 380 ns | 0 | 2694.74 | 380 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | NV12 | R8 | Native | n/a | 32x32 | 1 | 360 ns | 0 | 2844.44 | 360 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 570 ns | 0 | 1796.49 | 570 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 470 ns | 0 | 2178.72 | 470 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 430 ns | 0 | 2381.40 | 430 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 550 ns | 0 | 1861.82 | 550 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 470 ns | 0 | 2178.72 | 470 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 500 ns | 0 | 2048.00 | 500 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 520 ns | 0 | 1969.23 | 520 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | R8 | R8 | Native | n/a | 32x32 | 1 | 550 ns | 0 | 1861.82 | 550 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | GREY | R8 | Native | n/a | 32x32 | 1 | 350 ns | 0 | 2925.71 | 350 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | NV12 | R8 | Native | n/a | 32x32 | 1 | 350 ns | 0 | 2925.71 | 350 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 500 ns | 0 | 2048.00 | 500 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 450 ns | 0 | 2275.56 | 450 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 440 ns | 0 | 2327.27 | 440 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 500 ns | 0 | 2048.00 | 500 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 430 ns | 0 | 2381.40 | 430 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 420 ns | 0 | 2438.10 | 420 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 440 ns | 0 | 2327.27 | 440 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | R8 | R8 | Native | n/a | 32x32 | 1 | 10.55 us | 10 | 97.06 | 10.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | GREY | R8 | Native | n/a | 32x32 | 1 | 10.23 us | 9 | 100.10 | 10.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | NV12 | R8 | Native | n/a | 32x32 | 1 | 10.25 us | 10 | 99.90 | 10.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.17 us | 9 | 100.69 | 10.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 17.46 us | 17 | 58.65 | 17.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 17.33 us | 16 | 59.09 | 17.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 16.92 us | 16 | 60.52 | 16.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 16.92 us | 16 | 60.52 | 16.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 17.40 us | 16 | 58.85 | 17.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 21.79 us | 21 | 46.99 | 21.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | saturating motion trail heat-map accumulation | R8 | R8 | Native | n/a | 32x32 | 1 | 1.31 us | 1 | 781.68 | 1.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | saturating motion trail heat-map accumulation | GREY | GREY | Native | n/a | 32x32 | 1 | 1.08 us | 1 | 948.15 | 1.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | saturating heat-map decay | R8 | R8 | Native | n/a | 32x32 | 1 | 330 ns | 0 | 3103.03 | 330 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | saturating heat-map decay | GREY | GREY | Native | n/a | 32x32 | 1 | 300 ns | 0 | 3413.33 | 300 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RG24 | RG24 | Native | n/a | 32x32 | 1 | 6.35 us | 6 | 161.26 | 6.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 5.91 us | 5 | 173.27 | 5.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 5.80 us | 5 | 176.55 | 5.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BG24 | BG24 | Native | n/a | 32x32 | 1 | 5.70 us | 5 | 179.65 | 5.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGBA | RGBA | Native | n/a | 32x32 | 1 | 6.66 us | 6 | 153.75 | 6.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGRA | BGRA | Native | n/a | 32x32 | 1 | 5.95 us | 5 | 172.10 | 5.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | run-length connected motion-region extraction | R8 | R8 | Native | n/a | 32x32 | 1 | 11.17 us | 10 | 91.67 | 11.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | run-length connected motion-region extraction | GREY | GREY | Native | n/a | 32x32 | 1 | 11.00 us | 10 | 93.08 | 11.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
