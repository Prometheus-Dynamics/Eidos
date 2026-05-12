# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 10 | 162.34 us | 0 | 12773.59 | 1.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 10 | 159.38 us | 0 | 13010.66 | 1.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 10 | 158.40 us | 0 | 13091.16 | 1.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 10 | 163.46 us | 0 | 12685.67 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 10 | 166.59 us | 0 | 12447.10 | 1.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 10 | 155.85 us | 0 | 13305.27 | 1.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.56 ms | 0 | 1326.83 | 15.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.53 ms | 0 | 1355.04 | 15.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.98 ms | 1 | 520.50 | 39.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.99 ms | 1 | 519.33 | 39.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.07 ms | 1 | 509.26 | 40.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.10 ms | 1 | 505.44 | 41.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.14 ms | 1 | 500.96 | 41.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.94 ms | 1 | 525.71 | 39.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.98 ms | 1 | 520.71 | 39.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.97 ms | 1 | 522.68 | 39.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.95 ms | 1 | 525.35 | 39.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.99 ms | 1 | 519.09 | 39.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.96 ms | 1 | 523.88 | 39.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.93 ms | 1 | 527.09 | 39.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 10 | 86.71 us | 0 | 23914.47 | 867.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 10 | 111.84 us | 0 | 18541.44 | 1.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 106.42 us | 0 | 19485.79 | 1.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 968.05 us | 0 | 2142.05 | 9.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.05 ms | 1 | 679.09 | 30.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.06 ms | 1 | 676.60 | 30.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 707.53 | 29.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.00 ms | 1 | 691.47 | 29.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.07 ms | 1 | 675.87 | 30.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 706.50 | 29.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.08 ms | 0 | 1916.23 | 10.82 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.08 ms | 0 | 1921.11 | 10.79 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1961.01 | 10.57 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.52 ms | 1 | 824.49 | 25.15 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.55 | 53.64 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.39 ms | 2 | 384.54 | 53.92 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.42 ms | 2 | 382.61 | 54.20 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.30 | 53.54 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.41 ms | 2 | 383.32 | 54.10 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 383.82 | 54.03 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | R8 | R8 | Native | n/a | 1920x1080 | 10 | 12.01 ms | 5 | 172.63 | 120.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | GREY | R8 | Native | n/a | 1920x1080 | 10 | 11.94 ms | 5 | 173.69 | 119.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 11.86 ms | 5 | 174.84 | 118.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.79 ms | 5 | 175.89 | 117.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 19.12 ms | 9 | 108.43 | 191.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 19.12 ms | 9 | 108.48 | 191.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 19.00 ms | 9 | 109.15 | 189.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 18.95 ms | 9 | 109.41 | 189.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 19.40 ms | 9 | 106.91 | 193.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 19.74 ms | 9 | 105.03 | 197.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | R8 | R8 | Native | n/a | 1920x1080 | 10 | 14.82 ms | 7 | 139.94 | 148.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | GREY | R8 | Native | n/a | 1920x1080 | 10 | 14.81 ms | 7 | 139.97 | 148.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 14.67 ms | 7 | 141.38 | 146.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 15.28 ms | 7 | 135.72 | 152.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 23.49 ms | 11 | 88.26 | 234.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 22.73 ms | 10 | 91.24 | 227.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 22.89 ms | 11 | 90.60 | 228.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 22.85 ms | 11 | 90.75 | 228.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 23.28 ms | 11 | 89.09 | 232.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 22.46 ms | 10 | 92.32 | 224.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | R8 | R8 | Native | n/a | 1920x1080 | 10 | 826 ns | 0 | 2510411.62 | 8.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | GREY | R8 | Native | n/a | 1920x1080 | 10 | 761 ns | 0 | 2724835.74 | 7.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 639 ns | 0 | 3245070.42 | 6.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 512 ns | 0 | 4050000.00 | 5.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 601 ns | 0 | 3450249.58 | 6.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 598 ns | 0 | 3467558.53 | 5.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 516 ns | 0 | 4018604.65 | 5.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 582 ns | 0 | 3562886.60 | 5.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 529 ns | 0 | 3919848.77 | 5.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 555 ns | 0 | 3736216.22 | 5.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | R8 | R8 | Native | n/a | 1920x1080 | 10 | 496 ns | 0 | 4180645.16 | 4.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | GREY | R8 | Native | n/a | 1920x1080 | 10 | 420 ns | 0 | 4937142.86 | 4.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 604 ns | 0 | 3433112.58 | 6.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 459 ns | 0 | 4517647.06 | 4.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 424 ns | 0 | 4890566.04 | 4.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 470 ns | 0 | 4411914.89 | 4.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 439 ns | 0 | 4723462.41 | 4.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 473 ns | 0 | 4383932.35 | 4.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 542 ns | 0 | 3825830.26 | 5.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 482 ns | 0 | 4302074.69 | 4.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 10 | 179.18 us | 0 | 11572.85 | 1.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 10 | 178.77 us | 0 | 11599.00 | 1.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 182.52 us | 0 | 11361.13 | 1.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 945.83 us | 0 | 2192.37 | 9.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 729.46 | 28.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.88 ms | 1 | 720.57 | 28.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 732.87 | 28.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 721.34 | 28.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 728.10 | 28.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 731.82 | 28.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | saturating motion trail heat-map accumulation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 91.62 us | 0 | 22633.60 | 916.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | saturating motion trail heat-map accumulation | GREY | GREY | Native | n/a | 1920x1080 | 10 | 104.36 us | 0 | 19869.11 | 1.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | saturating heat-map decay | R8 | R8 | Native | n/a | 1920x1080 | 10 | 41.71 us | 0 | 49711.12 | 417.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | saturating heat-map decay | GREY | GREY | Native | n/a | 1920x1080 | 10 | 48.99 us | 0 | 42327.01 | 489.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.21 ms | 5 | 169.88 | 122.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.37 ms | 5 | 167.63 | 123.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.44 ms | 5 | 181.28 | 114.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.32 ms | 5 | 183.26 | 113.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.04 ms | 5 | 172.30 | 120.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.75 ms | 5 | 176.42 | 117.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | run-length connected motion-region extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 706.08 us | 0 | 2936.78 | 7.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | run-length connected motion-region extraction | GREY | GREY | Native | n/a | 1920x1080 | 10 | 706.58 us | 0 | 2934.72 | 7.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
