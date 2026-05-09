# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 5 | 159.51 us | 0 | 12999.49 | 797.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 5 | 158.10 us | 0 | 13115.58 | 790.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 5 | 158.17 us | 0 | 13110.28 | 790.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 5 | 158.48 us | 0 | 13084.14 | 792.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 5 | 168.38 us | 0 | 12315.00 | 841.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 5 | 160.52 us | 0 | 12917.86 | 802.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 1.46 ms | 0 | 1422.17 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 1.47 ms | 0 | 1407.83 | 7.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.28 ms | 2 | 484.23 | 21.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.30 ms | 2 | 482.13 | 21.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.29 ms | 2 | 483.28 | 21.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.29 ms | 2 | 483.14 | 21.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.28 ms | 2 | 484.11 | 21.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.46 ms | 2 | 464.89 | 22.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.47 ms | 2 | 464.22 | 22.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.47 ms | 2 | 463.56 | 22.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.31 ms | 2 | 481.57 | 21.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.38 ms | 2 | 473.24 | 21.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.31 ms | 2 | 480.62 | 21.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 4.30 ms | 2 | 482.22 | 21.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 5 | 23.59 ms | 11 | 87.90 | 117.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 5 | 23.64 ms | 11 | 87.73 | 118.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 23.35 ms | 11 | 88.79 | 116.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 23.12 ms | 11 | 89.70 | 115.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.70 ms | 16 | 59.76 | 173.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 35.55 ms | 17 | 58.32 | 177.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 38.59 ms | 18 | 53.73 | 192.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 38.51 ms | 18 | 53.84 | 192.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 41.85 ms | 20 | 49.55 | 209.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 38.58 ms | 18 | 53.75 | 192.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | R8 | R8 | Native | n/a | 1920x1080 | 5 | 21.30 ms | 10 | 97.36 | 106.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | GREY | R8 | Native | n/a | 1920x1080 | 5 | 21.36 ms | 10 | 97.07 | 106.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 21.29 ms | 10 | 97.38 | 106.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.44 ms | 10 | 96.71 | 107.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 36.35 ms | 17 | 57.04 | 181.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 35.62 ms | 17 | 58.21 | 178.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.68 ms | 16 | 59.80 | 173.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.66 ms | 16 | 59.83 | 173.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 35.57 ms | 17 | 58.30 | 177.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.99 ms | 16 | 59.26 | 174.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | R8 | R8 | Native | n/a | 1920x1080 | 5 | 11.13 ms | 5 | 186.34 | 55.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | GREY | R8 | Native | n/a | 1920x1080 | 5 | 11.72 ms | 5 | 176.94 | 58.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 11.26 ms | 5 | 184.16 | 56.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 11.17 ms | 5 | 185.66 | 55.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.18 ms | 8 | 114.07 | 90.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.27 ms | 8 | 113.47 | 91.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 17.73 ms | 8 | 116.95 | 88.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 17.71 ms | 8 | 117.08 | 88.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.23 ms | 8 | 113.75 | 91.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 17.69 ms | 8 | 117.23 | 88.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | R8 | R8 | Native | n/a | 1920x1080 | 5 | 13.84 ms | 6 | 149.82 | 69.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | GREY | R8 | Native | n/a | 1920x1080 | 5 | 13.79 ms | 6 | 150.41 | 68.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 13.77 ms | 6 | 150.57 | 68.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 13.83 ms | 6 | 149.95 | 69.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.76 ms | 10 | 95.31 | 108.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.57 ms | 10 | 96.12 | 107.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.15 ms | 10 | 98.06 | 105.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.01 ms | 10 | 98.69 | 105.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 22.10 ms | 10 | 93.82 | 110.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 21.28 ms | 10 | 97.46 | 106.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | R8 | R8 | Native | n/a | 1920x1080 | 5 | 848 ns | 0 | 2445283.02 | 4.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | GREY | R8 | Native | n/a | 1920x1080 | 5 | 632 ns | 0 | 3281012.66 | 3.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 460 ns | 0 | 4507826.09 | 2.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 854 ns | 0 | 2428103.04 | 4.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 606 ns | 0 | 3421782.18 | 3.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 584 ns | 0 | 3550684.93 | 2.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 808 ns | 0 | 2566336.63 | 4.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 520 ns | 0 | 3987692.31 | 2.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 844 ns | 0 | 2456872.04 | 4.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 872 ns | 0 | 2377981.65 | 4.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | R8 | R8 | Native | n/a | 1920x1080 | 5 | 446 ns | 0 | 4649327.35 | 2.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | GREY | R8 | Native | n/a | 1920x1080 | 5 | 362 ns | 0 | 5728176.80 | 1.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 344 ns | 0 | 6027906.98 | 1.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 358 ns | 0 | 5792178.77 | 1.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 440 ns | 0 | 4712727.27 | 2.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 356 ns | 0 | 5824719.10 | 1.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 606 ns | 0 | 3421782.18 | 3.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 444 ns | 0 | 4670270.27 | 2.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 462 ns | 0 | 4488311.69 | 2.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 934 ns | 0 | 2220128.48 | 4.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | R8 | R8 | Native | n/a | 1920x1080 | 5 | 18.74 ms | 9 | 110.68 | 93.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | GREY | R8 | Native | n/a | 1920x1080 | 5 | 18.80 ms | 9 | 110.30 | 94.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 18.76 ms | 9 | 110.53 | 93.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.59 ms | 8 | 111.54 | 92.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.36 ms | 16 | 60.36 | 171.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 34.70 ms | 16 | 59.75 | 173.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 32.56 ms | 15 | 63.68 | 162.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 32.61 ms | 15 | 63.58 | 163.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 33.01 ms | 15 | 62.81 | 165.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 32.61 ms | 15 | 63.59 | 163.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | saturating motion trail heat-map accumulation | R8 | R8 | Native | n/a | 1920x1080 | 5 | 77.56 us | 0 | 26733.71 | 387.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | saturating motion trail heat-map accumulation | GREY | GREY | Native | n/a | 1920x1080 | 5 | 74.73 us | 0 | 27749.01 | 373.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | saturating heat-map decay | R8 | R8 | Native | n/a | 1920x1080 | 5 | 30.83 us | 0 | 67259.16 | 154.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | saturating heat-map decay | GREY | GREY | Native | n/a | 1920x1080 | 5 | 29.04 us | 0 | 71400.04 | 145.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 11.89 ms | 5 | 174.38 | 59.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 11.95 ms | 5 | 173.49 | 59.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 11.49 ms | 5 | 180.47 | 57.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 11.55 ms | 5 | 179.59 | 57.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 13.20 ms | 6 | 157.08 | 66.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 11.48 ms | 5 | 180.58 | 57.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | run-length connected motion-region extraction | R8 | R8 | Native | n/a | 1920x1080 | 5 | 21.59 ms | 10 | 96.04 | 107.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | run-length connected motion-region extraction | GREY | GREY | Native | n/a | 1920x1080 | 5 | 20.17 ms | 9 | 102.82 | 100.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
