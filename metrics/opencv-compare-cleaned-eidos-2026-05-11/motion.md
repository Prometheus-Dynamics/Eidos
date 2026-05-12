# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 60 | 151.68 us | 0 | 13670.53 | 9.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 60 | 154.31 us | 0 | 13438.15 | 9.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 60 | 152.03 us | 0 | 13639.32 | 9.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 60 | 157.38 us | 0 | 13175.92 | 9.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 60 | 150.38 us | 0 | 13789.25 | 9.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 60 | 151.87 us | 0 | 13654.05 | 9.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.49 ms | 0 | 1393.64 | 89.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.53 ms | 0 | 1358.31 | 91.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 4.24 ms | 2 | 488.72 | 254.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 4.22 ms | 2 | 490.94 | 253.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 4.15 ms | 2 | 499.77 | 248.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 4.14 ms | 1 | 500.37 | 248.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.63 ms | 1 | 571.94 | 217.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.61 ms | 1 | 574.83 | 216.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.59 ms | 1 | 578.25 | 215.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.61 ms | 1 | 574.52 | 216.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 4.34 ms | 2 | 477.85 | 260.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 4.33 ms | 2 | 478.78 | 259.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.48 ms | 1 | 595.08 | 209.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.46 ms | 1 | 599.88 | 207.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 60 | 81.41 us | 0 | 25472.32 | 4.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 60 | 83.27 us | 0 | 24901.83 | 5.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 86.44 us | 0 | 23988.62 | 5.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 880.10 us | 0 | 2356.09 | 52.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.90 ms | 1 | 715.40 | 173.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.89 ms | 1 | 717.82 | 173.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.82 ms | 1 | 736.20 | 169.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.88 ms | 1 | 719.44 | 172.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.96 ms | 1 | 700.62 | 177.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.86 ms | 1 | 725.04 | 171.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.09 ms | 0 | 1909.93 | 65.14 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | GREY | R8 | Native | n/a | 1920x1080 | 60 | 1.05 ms | 0 | 1979.76 | 62.84 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 1.05 ms | 0 | 1979.24 | 62.86 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.48 ms | 1 | 837.21 | 148.61 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.13 ms | 2 | 404.25 | 307.77 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.22 ms | 2 | 397.00 | 313.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.30 ms | 2 | 391.31 | 317.94 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.12 ms | 2 | 404.92 | 307.26 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.12 ms | 2 | 405.02 | 307.18 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.12 ms | 2 | 404.65 | 307.46 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | R8 | R8 | Native | n/a | 1920x1080 | 60 | 12.23 ms | 5 | 169.57 | 733.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | GREY | R8 | Native | n/a | 1920x1080 | 60 | 11.74 ms | 5 | 176.60 | 704.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 11.41 ms | 5 | 181.72 | 684.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 11.62 ms | 5 | 178.42 | 697.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 18.70 ms | 9 | 110.86 | 1122.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 19.09 ms | 9 | 108.65 | 1145.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 18.57 ms | 8 | 111.66 | 1114.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 18.54 ms | 8 | 111.86 | 1112.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 19.43 ms | 9 | 106.72 | 1165.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | exponential running-average background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 18.50 ms | 8 | 112.09 | 1109.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | R8 | R8 | Native | n/a | 1920x1080 | 60 | 14.91 ms | 7 | 139.10 | 894.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | GREY | R8 | Native | n/a | 1920x1080 | 60 | 14.90 ms | 7 | 139.20 | 893.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 14.94 ms | 7 | 138.77 | 896.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 14.81 ms | 7 | 139.98 | 888.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 22.66 ms | 10 | 91.51 | 1359.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 22.88 ms | 11 | 90.63 | 1372.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 22.21 ms | 10 | 93.35 | 1332.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 22.13 ms | 10 | 93.69 | 1327.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 22.87 ms | 11 | 90.65 | 1372.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running mean/variance sigma-gated background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 22.57 ms | 10 | 91.89 | 1353.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | R8 | R8 | Native | n/a | 1920x1080 | 60 | 292 ns | 0 | 7101369.86 | 17.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | GREY | R8 | Native | n/a | 1920x1080 | 60 | 327 ns | 0 | 6341284.40 | 19.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 278 ns | 0 | 7458992.81 | 16.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 270 ns | 0 | 7680000.00 | 16.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 273 ns | 0 | 7595604.40 | 16.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 277 ns | 0 | 7485920.58 | 16.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 275 ns | 0 | 7540363.64 | 16.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 289 ns | 0 | 7175086.51 | 17.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 280 ns | 0 | 7405714.29 | 16.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 271 ns | 0 | 7651660.52 | 16.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | R8 | R8 | Native | n/a | 1920x1080 | 60 | 440 ns | 0 | 4712727.27 | 26.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | GREY | R8 | Native | n/a | 1920x1080 | 60 | 245 ns | 0 | 8463673.47 | 14.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 259 ns | 0 | 8006177.61 | 15.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 260 ns | 0 | 7975384.62 | 15.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 283 ns | 0 | 7327208.48 | 16.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 263 ns | 0 | 7884410.65 | 15.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 270 ns | 0 | 7680000.00 | 16.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 261 ns | 0 | 7944827.59 | 15.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 259 ns | 0 | 8006177.61 | 15.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 280 ns | 0 | 7405714.29 | 16.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 60 | 175.60 us | 0 | 11808.39 | 10.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 60 | 164.07 us | 0 | 12638.12 | 9.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 167.42 us | 0 | 12385.84 | 10.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 918.85 us | 0 | 2256.73 | 55.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.06 ms | 1 | 510.88 | 243.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.16 ms | 2 | 498.75 | 249.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.24 ms | 1 | 640.82 | 194.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.24 ms | 1 | 639.15 | 194.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.14 ms | 1 | 500.76 | 248.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.21 ms | 1 | 646.97 | 192.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | saturating motion trail heat-map accumulation | R8 | R8 | Native | n/a | 1920x1080 | 60 | 78.83 us | 0 | 26304.04 | 4.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | saturating motion trail heat-map accumulation | GREY | GREY | Native | n/a | 1920x1080 | 60 | 79.24 us | 0 | 26167.28 | 4.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | saturating heat-map decay | R8 | R8 | Native | n/a | 1920x1080 | 60 | 29.72 us | 0 | 69768.85 | 1.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | saturating heat-map decay | GREY | GREY | Native | n/a | 1920x1080 | 60 | 29.16 us | 0 | 71106.23 | 1.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 11.72 ms | 5 | 176.95 | 703.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 11.84 ms | 5 | 175.20 | 710.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 10.87 ms | 5 | 190.78 | 652.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 10.97 ms | 5 | 189.09 | 657.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 11.91 ms | 5 | 174.16 | 714.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 11.43 ms | 5 | 181.38 | 685.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | run-length connected motion-region extraction | R8 | R8 | Native | n/a | 1920x1080 | 60 | 712.08 us | 0 | 2912.04 | 42.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | run-length connected motion-region extraction | GREY | GREY | Native | n/a | 1920x1080 | 60 | 706.75 us | 0 | 2933.99 | 42.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
