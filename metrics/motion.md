# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference | absolute luma difference with threshold | R8 | R8 | Native | Native | 640x480 | 1 | 3.30 ms | 10 | 93.22 | 3.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | R8 | GREY | Native | Native | 640x480 | 1 | 3.52 ms | 11 | 87.35 | 3.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | GREY | R8 | Native | Native | 640x480 | 1 | 3.38 ms | 11 | 90.89 | 3.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | GREY | GREY | Native | Native | 640x480 | 1 | 3.26 ms | 10 | 94.34 | 3.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | NV12 | R8 | Native | Native | 640x480 | 1 | 3.71 ms | 12 | 82.82 | 3.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | NV12 | GREY | Native | Native | 640x480 | 1 | 3.23 ms | 10 | 95.15 | 3.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 3.23 ms | 10 | 94.98 | 3.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 3.28 ms | 10 | 93.58 | 3.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.50 ms | 17 | 55.82 | 5.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.56 ms | 18 | 55.29 | 5.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.62 ms | 18 | 54.67 | 5.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.46 ms | 17 | 56.24 | 5.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.32 ms | 17 | 57.79 | 5.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.37 ms | 17 | 57.20 | 5.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.37 ms | 17 | 57.22 | 5.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.48 ms | 17 | 56.05 | 5.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.57 ms | 18 | 55.18 | 5.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.60 ms | 18 | 54.82 | 5.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.34 ms | 17 | 57.52 | 5.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.34 ms | 17 | 57.55 | 5.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 640x480 | 1 | 4.13 ms | 13 | 74.38 | 4.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 640x480 | 1 | 3.93 ms | 12 | 78.13 | 3.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 640x480 | 1 | 3.96 ms | 12 | 77.62 | 3.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 3.96 ms | 12 | 77.58 | 3.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.72 ms | 18 | 53.67 | 5.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.46 ms | 17 | 56.22 | 5.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.36 ms | 17 | 57.26 | 5.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.31 ms | 17 | 57.88 | 5.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.70 ms | 18 | 53.94 | 5.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.47 ms | 17 | 56.18 | 5.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | R8 | R8 | Native | n/a | 640x480 | 1 | 3.42 ms | 11 | 89.86 | 3.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | GREY | R8 | Native | n/a | 640x480 | 1 | 3.50 ms | 11 | 87.79 | 3.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | NV12 | R8 | Native | n/a | 640x480 | 1 | 3.40 ms | 11 | 90.30 | 3.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 3.72 ms | 12 | 82.50 | 3.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.61 ms | 18 | 54.75 | 5.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.60 ms | 18 | 54.89 | 5.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.55 ms | 18 | 55.35 | 5.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.44 ms | 17 | 56.49 | 5.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.56 ms | 18 | 55.26 | 5.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.47 ms | 17 | 56.11 | 5.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | R8 | R8 | Native | n/a | 640x480 | 1 | 1.70 ms | 5 | 180.50 | 1.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | GREY | R8 | Native | n/a | 640x480 | 1 | 1.67 ms | 5 | 184.21 | 1.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | NV12 | R8 | Native | n/a | 640x480 | 1 | 1.64 ms | 5 | 187.41 | 1.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 1.64 ms | 5 | 187.85 | 1.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.89 ms | 9 | 106.32 | 2.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 3.01 ms | 9 | 102.14 | 3.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.72 ms | 8 | 112.78 | 2.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 3.19 ms | 10 | 96.20 | 3.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 4.28 ms | 13 | 71.82 | 4.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.95 ms | 9 | 104.12 | 2.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | R8 | R8 | Native | n/a | 640x480 | 1 | 1.77 ms | 5 | 173.19 | 1.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | GREY | R8 | Native | n/a | 640x480 | 1 | 2.02 ms | 6 | 152.41 | 2.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | NV12 | R8 | Native | n/a | 640x480 | 1 | 1.81 ms | 5 | 169.43 | 1.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 1.82 ms | 5 | 168.81 | 1.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 3.44 ms | 11 | 89.37 | 3.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.83 ms | 9 | 108.52 | 2.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.90 ms | 9 | 105.75 | 2.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.78 ms | 9 | 110.60 | 2.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 3.21 ms | 10 | 95.59 | 3.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.77 ms | 9 | 110.81 | 2.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | R8 | R8 | Native | n/a | 640x480 | 1 | 1.91 us | 0 | 160837.70 | 1.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | GREY | R8 | Native | n/a | 640x480 | 1 | 1.17 us | 0 | 262564.10 | 1.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | NV12 | R8 | Native | n/a | 640x480 | 1 | 2.03 us | 0 | 151330.05 | 2.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.49 us | 0 | 123373.49 | 2.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 3.74 us | 0 | 82139.04 | 3.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.80 us | 0 | 109714.29 | 2.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 1.38 us | 0 | 222608.70 | 1.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 3.40 us | 0 | 90352.94 | 3.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.60 us | 0 | 118153.85 | 2.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.04 us | 0 | 150588.24 | 2.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | R8 | R8 | Native | n/a | 640x480 | 1 | 3.49 us | 0 | 88022.92 | 3.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | GREY | R8 | Native | n/a | 640x480 | 1 | 2.02 us | 0 | 152079.21 | 2.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | NV12 | R8 | Native | n/a | 640x480 | 1 | 1.76 us | 0 | 174545.45 | 1.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 1.34 us | 0 | 229253.73 | 1.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.59 us | 0 | 118610.04 | 2.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 8.63 us | 0 | 35596.76 | 8.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.03 us | 0 | 151330.05 | 2.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.00 us | 0 | 153600.00 | 2.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.10 us | 0 | 60235.29 | 5.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.04 us | 0 | 150588.24 | 2.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | R8 | R8 | Native | n/a | 640x480 | 1 | 2.95 ms | 9 | 104.24 | 2.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | GREY | R8 | Native | n/a | 640x480 | 1 | 2.93 ms | 9 | 104.68 | 2.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | NV12 | R8 | Native | n/a | 640x480 | 1 | 3.05 ms | 9 | 100.73 | 3.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 3.13 ms | 10 | 98.09 | 3.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.29 ms | 17 | 58.04 | 5.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.28 ms | 17 | 58.15 | 5.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.11 ms | 16 | 60.14 | 5.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.10 ms | 16 | 60.23 | 5.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.28 ms | 17 | 58.16 | 5.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.45 ms | 17 | 56.39 | 5.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | motion trail heat-map accumulation | R8 | R8 | Native | n/a | 640x480 | 1 | 22.03 us | 0 | 13944.62 | 22.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | motion trail heat-map accumulation | GREY | GREY | Native | n/a | 640x480 | 1 | 28.27 us | 0 | 10866.64 | 28.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | heat-map decay | R8 | R8 | Native | n/a | 640x480 | 1 | 5.52 us | 0 | 55642.09 | 5.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | heat-map decay | GREY | GREY | Native | n/a | 640x480 | 1 | 7.02 us | 0 | 43760.68 | 7.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RG24 | RG24 | Native | n/a | 640x480 | 1 | 1.82 ms | 5 | 169.00 | 1.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGB3 | RGB3 | Native | n/a | 640x480 | 1 | 1.82 ms | 5 | 168.84 | 1.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGR3 | BGR3 | Native | n/a | 640x480 | 1 | 1.74 ms | 5 | 176.07 | 1.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BG24 | BG24 | Native | n/a | 640x480 | 1 | 1.76 ms | 5 | 174.53 | 1.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGBA | RGBA | Native | n/a | 640x480 | 1 | 2.26 ms | 7 | 135.89 | 2.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGRA | BGRA | Native | n/a | 640x480 | 1 | 1.75 ms | 5 | 175.24 | 1.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | motion mask region extraction | R8 | R8 | Native | n/a | 640x480 | 1 | 4.12 ms | 13 | 74.55 | 4.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | motion mask region extraction | GREY | GREY | Native | n/a | 640x480 | 1 | 3.26 ms | 10 | 94.26 | 3.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | R8 | R8 | Native | Native | 1280x720 | 1 | 14.36 ms | 15 | 64.19 | 14.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | R8 | GREY | Native | Native | 1280x720 | 1 | 10.47 ms | 11 | 88.06 | 10.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | GREY | R8 | Native | Native | 1280x720 | 1 | 10.49 ms | 11 | 87.87 | 10.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | GREY | GREY | Native | Native | 1280x720 | 1 | 10.46 ms | 11 | 88.10 | 10.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | NV12 | R8 | Native | Native | 1280x720 | 1 | 11.27 ms | 12 | 81.77 | 11.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | NV12 | GREY | Native | Native | 1280x720 | 1 | 9.97 ms | 10 | 92.47 | 9.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 10.12 ms | 10 | 91.04 | 10.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 9.93 ms | 10 | 92.85 | 9.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 17.22 ms | 18 | 53.52 | 17.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 17.42 ms | 18 | 52.90 | 17.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 17.97 ms | 19 | 51.29 | 17.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 17.64 ms | 19 | 52.24 | 17.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 16.84 ms | 18 | 54.71 | 16.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 21.22 ms | 23 | 43.44 | 21.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 17.85 ms | 19 | 51.63 | 17.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 20.83 ms | 22 | 44.24 | 20.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 19.41 ms | 21 | 47.49 | 19.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 17.25 ms | 18 | 53.42 | 17.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 18.03 ms | 19 | 51.13 | 18.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 16.62 ms | 18 | 55.46 | 16.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1280x720 | 1 | 11.75 ms | 12 | 78.45 | 11.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1280x720 | 1 | 11.62 ms | 12 | 79.28 | 11.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1280x720 | 1 | 11.78 ms | 12 | 78.27 | 11.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 11.86 ms | 12 | 77.68 | 11.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.20 ms | 17 | 56.89 | 16.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.21 ms | 17 | 56.84 | 16.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.72 ms | 17 | 58.61 | 15.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.39 ms | 16 | 59.87 | 15.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.98 ms | 17 | 57.68 | 15.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.99 ms | 17 | 57.62 | 15.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | R8 | R8 | Native | n/a | 1280x720 | 1 | 10.14 ms | 10 | 90.93 | 10.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | GREY | R8 | Native | n/a | 1280x720 | 1 | 9.81 ms | 10 | 93.93 | 9.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | NV12 | R8 | Native | n/a | 1280x720 | 1 | 9.76 ms | 10 | 94.41 | 9.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 9.86 ms | 10 | 93.49 | 9.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 17.14 ms | 18 | 53.77 | 17.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.55 ms | 17 | 55.69 | 16.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.32 ms | 17 | 56.47 | 16.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.39 ms | 17 | 56.22 | 16.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.67 ms | 18 | 55.30 | 16.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.40 ms | 17 | 56.19 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | R8 | R8 | Native | n/a | 1280x720 | 1 | 4.89 ms | 5 | 188.65 | 4.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | GREY | R8 | Native | n/a | 1280x720 | 1 | 4.90 ms | 5 | 188.17 | 4.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | NV12 | R8 | Native | n/a | 1280x720 | 1 | 4.92 ms | 5 | 187.41 | 4.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 4.94 ms | 5 | 186.63 | 4.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 8.17 ms | 8 | 112.76 | 8.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 8.19 ms | 8 | 112.57 | 8.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 7.97 ms | 8 | 115.66 | 7.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 7.91 ms | 8 | 116.44 | 7.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 8.70 ms | 9 | 105.96 | 8.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 7.94 ms | 8 | 116.13 | 7.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | R8 | R8 | Native | n/a | 1280x720 | 1 | 5.08 ms | 5 | 181.48 | 5.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | GREY | R8 | Native | n/a | 1280x720 | 1 | 5.18 ms | 5 | 177.98 | 5.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | NV12 | R8 | Native | n/a | 1280x720 | 1 | 5.07 ms | 5 | 181.62 | 5.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 5.13 ms | 5 | 179.50 | 5.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 8.67 ms | 9 | 106.31 | 8.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 9.85 ms | 10 | 93.54 | 9.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 9.18 ms | 9 | 100.43 | 9.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 9.10 ms | 9 | 101.25 | 9.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 9.76 ms | 10 | 94.39 | 9.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 9.10 ms | 9 | 101.28 | 9.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | R8 | R8 | Native | n/a | 1280x720 | 1 | 2.49 us | 0 | 370120.48 | 2.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | GREY | R8 | Native | n/a | 1280x720 | 1 | 2.99 us | 0 | 308227.42 | 2.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | NV12 | R8 | Native | n/a | 1280x720 | 1 | 2.30 us | 0 | 400695.65 | 2.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 2.64 us | 0 | 349090.91 | 2.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 5.49 us | 0 | 167868.85 | 5.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 3.69 us | 0 | 249756.10 | 3.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 3.75 us | 0 | 245760.00 | 3.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 3.84 us | 0 | 240000.00 | 3.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 4.37 us | 0 | 210892.45 | 4.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 3.96 us | 0 | 232727.27 | 3.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | R8 | R8 | Native | n/a | 1280x720 | 1 | 1.73 us | 0 | 532716.76 | 1.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | GREY | R8 | Native | n/a | 1280x720 | 1 | 2.03 us | 0 | 453990.15 | 2.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | NV12 | R8 | Native | n/a | 1280x720 | 1 | 1.50 us | 0 | 614400.00 | 1.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 3.60 us | 0 | 256000.00 | 3.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 3.84 us | 0 | 240000.00 | 3.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 2.84 us | 0 | 324507.04 | 2.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 5.60 us | 0 | 164571.43 | 5.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 3.59 us | 0 | 256713.09 | 3.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 3.71 us | 0 | 248409.70 | 3.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 5.93 us | 0 | 155413.15 | 5.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | R8 | R8 | Native | n/a | 1280x720 | 1 | 8.54 ms | 9 | 107.86 | 8.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | GREY | R8 | Native | n/a | 1280x720 | 1 | 8.60 ms | 9 | 107.22 | 8.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | NV12 | R8 | Native | n/a | 1280x720 | 1 | 8.55 ms | 9 | 107.79 | 8.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 8.52 ms | 9 | 108.22 | 8.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.26 ms | 16 | 60.38 | 15.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.27 ms | 16 | 60.36 | 15.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 14.89 ms | 16 | 61.90 | 14.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 14.96 ms | 16 | 61.59 | 14.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.35 ms | 16 | 60.05 | 15.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 14.83 ms | 16 | 62.14 | 14.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | motion trail heat-map accumulation | R8 | R8 | Native | n/a | 1280x720 | 1 | 64.82 us | 0 | 14217.61 | 64.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | motion trail heat-map accumulation | GREY | GREY | Native | n/a | 1280x720 | 1 | 48.74 us | 0 | 18908.11 | 48.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | heat-map decay | R8 | R8 | Native | n/a | 1280x720 | 1 | 20.44 us | 0 | 45085.86 | 20.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | heat-map decay | GREY | GREY | Native | n/a | 1280x720 | 1 | 19.25 us | 0 | 47872.84 | 19.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RG24 | RG24 | Native | n/a | 1280x720 | 1 | 5.29 ms | 5 | 174.11 | 5.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGB3 | RGB3 | Native | n/a | 1280x720 | 1 | 5.29 ms | 5 | 174.14 | 5.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGR3 | BGR3 | Native | n/a | 1280x720 | 1 | 5.02 ms | 5 | 183.67 | 5.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BG24 | BG24 | Native | n/a | 1280x720 | 1 | 5.38 ms | 5 | 171.36 | 5.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGBA | RGBA | Native | n/a | 1280x720 | 1 | 5.19 ms | 5 | 177.74 | 5.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGRA | BGRA | Native | n/a | 1280x720 | 1 | 5.35 ms | 5 | 172.27 | 5.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | motion mask region extraction | R8 | R8 | Native | n/a | 1280x720 | 1 | 10.31 ms | 11 | 89.36 | 10.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | motion mask region extraction | GREY | GREY | Native | n/a | 1280x720 | 1 | 13.83 ms | 15 | 66.63 | 13.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | R8 | R8 | Native | Native | 1920x1080 | 1 | 21.42 ms | 10 | 96.82 | 21.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | R8 | GREY | Native | Native | 1920x1080 | 1 | 21.46 ms | 10 | 96.64 | 21.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | GREY | R8 | Native | Native | 1920x1080 | 1 | 24.89 ms | 12 | 83.32 | 24.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | GREY | GREY | Native | Native | 1920x1080 | 1 | 21.60 ms | 10 | 96.01 | 21.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | NV12 | R8 | Native | Native | 1920x1080 | 1 | 21.63 ms | 10 | 95.85 | 21.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | NV12 | GREY | Native | Native | 1920x1080 | 1 | 21.57 ms | 10 | 96.11 | 21.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 21.87 ms | 10 | 94.81 | 21.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 22.05 ms | 10 | 94.04 | 22.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 36.48 ms | 17 | 56.84 | 36.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 36.74 ms | 17 | 56.43 | 36.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 36.61 ms | 17 | 56.65 | 36.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 39.69 ms | 19 | 52.24 | 39.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 36.68 ms | 17 | 56.53 | 36.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 35.76 ms | 17 | 57.99 | 35.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 38.91 ms | 18 | 53.29 | 38.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 35.69 ms | 17 | 58.10 | 35.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 36.30 ms | 17 | 57.13 | 36.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 36.25 ms | 17 | 57.20 | 36.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 35.82 ms | 17 | 57.89 | 35.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 36.28 ms | 17 | 57.16 | 36.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 1 | 26.29 ms | 12 | 78.87 | 26.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 1 | 25.80 ms | 12 | 80.37 | 25.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 26.16 ms | 12 | 79.27 | 26.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 26.26 ms | 12 | 78.97 | 26.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 37.80 ms | 18 | 54.86 | 37.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 36.18 ms | 17 | 57.32 | 36.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 39.41 ms | 19 | 52.62 | 39.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 35.95 ms | 17 | 57.68 | 35.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 37.84 ms | 18 | 54.80 | 37.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 35.80 ms | 17 | 57.93 | 35.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | R8 | R8 | Native | n/a | 1920x1080 | 1 | 22.78 ms | 10 | 91.02 | 22.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | GREY | R8 | Native | n/a | 1920x1080 | 1 | 22.59 ms | 10 | 91.78 | 22.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 22.53 ms | 10 | 92.03 | 22.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 22.37 ms | 10 | 92.71 | 22.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 37.52 ms | 18 | 55.26 | 37.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 37.36 ms | 18 | 55.50 | 37.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 36.48 ms | 17 | 56.84 | 36.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 36.12 ms | 17 | 57.41 | 36.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 39.31 ms | 18 | 52.75 | 39.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | two-threshold luma motion mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 37.33 ms | 18 | 55.55 | 37.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | R8 | R8 | Native | n/a | 1920x1080 | 1 | 11.47 ms | 5 | 180.72 | 11.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | GREY | R8 | Native | n/a | 1920x1080 | 1 | 11.10 ms | 5 | 186.85 | 11.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 12.13 ms | 5 | 171.00 | 12.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 11.27 ms | 5 | 183.94 | 11.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 19.65 ms | 9 | 105.55 | 19.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 18.88 ms | 9 | 109.81 | 18.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 17.81 ms | 8 | 116.46 | 17.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 17.71 ms | 8 | 117.10 | 17.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 19.36 ms | 9 | 107.12 | 19.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_average_background | running average background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 18.66 ms | 8 | 111.11 | 18.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | R8 | R8 | Native | n/a | 1920x1080 | 1 | 12.97 ms | 6 | 159.88 | 12.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | GREY | R8 | Native | n/a | 1920x1080 | 1 | 11.47 ms | 5 | 180.73 | 11.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 12.22 ms | 5 | 169.62 | 12.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 12.87 ms | 6 | 161.08 | 12.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 20.22 ms | 9 | 102.54 | 20.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 20.45 ms | 9 | 101.37 | 20.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 20.33 ms | 9 | 102.01 | 20.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 20.23 ms | 9 | 102.49 | 20.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 20.85 ms | 10 | 99.47 | 20.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| running_variance_background | running variance background model | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 20.48 ms | 9 | 101.25 | 20.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | R8 | R8 | Native | n/a | 1920x1080 | 1 | 4.34 us | 0 | 477677.95 | 4.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | GREY | R8 | Native | n/a | 1920x1080 | 1 | 4.76 us | 0 | 435630.25 | 4.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 4.37 us | 0 | 474508.01 | 4.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 5.01 us | 0 | 413892.22 | 5.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 4.31 us | 0 | 481113.69 | 4.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 4.11 us | 0 | 504525.55 | 4.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 4.56 us | 0 | 454736.84 | 4.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 4.28 us | 0 | 484485.98 | 4.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 4.09 us | 0 | 506868.74 | 4.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse_lucas_kanade | sparse Lucas-Kanade planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 4.57 us | 0 | 453741.79 | 4.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | R8 | R8 | Native | n/a | 1920x1080 | 1 | 4.68 us | 0 | 443076.92 | 4.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | GREY | R8 | Native | n/a | 1920x1080 | 1 | 2.50 us | 0 | 829440.00 | 2.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 2.73 us | 0 | 759560.44 | 2.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 4.90 us | 0 | 423183.67 | 4.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 4.97 us | 0 | 417223.34 | 4.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 3.78 us | 0 | 548571.43 | 3.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 3.51 us | 0 | 590769.23 | 3.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 3.74 us | 0 | 554438.50 | 3.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 3.72 us | 0 | 557419.35 | 3.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense_block_matching | dense block-matching planning | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 4.06 us | 0 | 510613.15 | 4.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | R8 | R8 | Native | n/a | 1920x1080 | 1 | 19.73 ms | 9 | 105.09 | 19.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | GREY | R8 | Native | n/a | 1920x1080 | 1 | 19.53 ms | 9 | 106.16 | 19.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 19.27 ms | 9 | 107.59 | 19.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 19.17 ms | 9 | 108.18 | 19.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 34.87 ms | 16 | 59.46 | 34.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 34.35 ms | 16 | 60.37 | 34.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 33.34 ms | 16 | 62.20 | 33.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 33.64 ms | 16 | 61.64 | 33.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 34.76 ms | 16 | 59.66 | 34.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global luma scene-change score | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 33.73 ms | 16 | 61.48 | 33.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | motion trail heat-map accumulation | R8 | R8 | Native | n/a | 1920x1080 | 1 | 189.72 us | 0 | 10929.62 | 189.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| trail_motion | motion trail heat-map accumulation | GREY | GREY | Native | n/a | 1920x1080 | 1 | 112.12 us | 0 | 18494.14 | 112.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | heat-map decay | R8 | R8 | Native | n/a | 1920x1080 | 1 | 66.42 us | 0 | 31219.04 | 66.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| heat_map_fade | heat-map decay | GREY | GREY | Native | n/a | 1920x1080 | 1 | 51.85 us | 0 | 39992.29 | 51.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RG24 | RG24 | Native | n/a | 1920x1080 | 1 | 12.38 ms | 5 | 167.50 | 12.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGB3 | RGB3 | Native | n/a | 1920x1080 | 1 | 12.13 ms | 5 | 170.93 | 12.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGR3 | BGR3 | Native | n/a | 1920x1080 | 1 | 12.62 ms | 6 | 164.25 | 12.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BG24 | BG24 | Native | n/a | 1920x1080 | 1 | 12.29 ms | 5 | 168.79 | 12.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | RGBA | RGBA | Native | n/a | 1920x1080 | 1 | 11.96 ms | 5 | 173.44 | 11.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| highlight_motion | packed-frame mask highlight | BGRA | BGRA | Native | n/a | 1920x1080 | 1 | 11.58 ms | 5 | 179.13 | 11.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | motion mask region extraction | R8 | R8 | Native | n/a | 1920x1080 | 1 | 24.09 ms | 11 | 86.06 | 24.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | motion mask region extraction | GREY | GREY | Native | n/a | 1920x1080 | 1 | 23.34 ms | 11 | 88.86 | 23.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
