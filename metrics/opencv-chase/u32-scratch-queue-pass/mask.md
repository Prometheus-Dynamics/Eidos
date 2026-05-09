# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 26.14 ms | 12 | 79.33 | 522.76 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 25.94 ms | 12 | 79.95 | 518.71 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 25.10 ms | 12 | 82.62 | 501.97 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 25.86 ms | 12 | 80.20 | 517.12 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 24.94 ms | 12 | 83.14 | 498.82 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 24.90 ms | 12 | 83.29 | 497.94 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 26.27 ms | 12 | 78.92 | 525.48 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 26.29 ms | 12 | 78.87 | 525.79 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 32.82 ms | 15 | 63.17 | 656.50 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 33.06 ms | 15 | 62.72 | 661.18 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 33.68 ms | 16 | 61.57 | 673.62 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 33.64 ms | 16 | 61.64 | 672.85 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 33.28 ms | 16 | 62.31 | 665.59 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 33.32 ms | 16 | 62.23 | 666.44 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 33.11 ms | 15 | 62.63 | 662.23 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 33.54 ms | 16 | 61.82 | 670.80 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 33.44 ms | 16 | 62.00 | 668.86 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 33.47 ms | 16 | 61.95 | 669.47 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 33.57 ms | 16 | 61.77 | 671.35 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 33.04 ms | 15 | 62.76 | 660.82 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.03 ms | 0 | 2022.01 | 20.51 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | GREY | GREY | Native | n/a | 1920x1080 | 20 | 945.15 us | 0 | 2193.93 | 18.90 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 20 | 5.56 ms | 2 | 373.17 | 111.13 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 20 | 5.56 ms | 2 | 372.80 | 111.24 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.39 ms | 1 | 866.17 | 47.88 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | GREY | Native | n/a | 1920x1080 | 20 | 2.42 ms | 1 | 856.70 | 48.41 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | R8 | Native | n/a | 1920x1080 | 20 | 2.47 ms | 1 | 839.48 | 49.40 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | GREY | Native | n/a | 1920x1080 | 20 | 2.44 ms | 1 | 849.69 | 48.81 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 2.40 ms | 1 | 862.77 | 48.07 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 2.42 ms | 1 | 856.32 | 48.43 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.17 ms | 1 | 955.69 | 43.39 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 2.19 ms | 1 | 947.99 | 43.75 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.08 ms | 1 | 994.93 | 41.68 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 2.10 ms | 1 | 988.50 | 41.95 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.09 ms | 1 | 992.47 | 41.79 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 2.08 ms | 1 | 997.92 | 41.56 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.10 ms | 1 | 985.49 | 42.08 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 2.10 ms | 1 | 986.53 | 42.04 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.10 ms | 1 | 987.41 | 42.00 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 2.07 ms | 0 | 1001.72 | 41.40 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.05 ms | 0 | 1009.17 | 41.10 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 2.02 ms | 0 | 1027.42 | 40.37 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.05 ms | 0 | 1012.87 | 40.95 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 2.03 ms | 0 | 1019.25 | 40.69 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
