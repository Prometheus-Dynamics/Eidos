# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold | fixed >= scalar threshold over luma source | R8 | R8 | Native | Native | 1920x1080 | 20 | 51.95 us | 0 | 39916.84 | 1.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | R8 | GREY | Native | Native | 1920x1080 | 20 | 50.94 us | 0 | 40707.51 | 1.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | R8 | Native | Native | 1920x1080 | 20 | 48.59 us | 0 | 42678.08 | 971.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | GREY | Native | Native | 1920x1080 | 20 | 53.22 us | 0 | 38962.06 | 1.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | R8 | Native | Native | 1920x1080 | 20 | 64.07 us | 0 | 32363.09 | 1.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | GREY | Native | Native | 1920x1080 | 20 | 54.55 us | 0 | 38011.44 | 1.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 87.05 us | 0 | 23822.16 | 1.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 85.57 us | 0 | 24232.79 | 1.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.53 ms | 0 | 1352.50 | 30.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.53 ms | 0 | 1357.92 | 30.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.66 ms | 0 | 1249.42 | 33.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.52 ms | 0 | 1361.43 | 30.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.53 ms | 0 | 1353.75 | 30.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.52 ms | 0 | 1361.78 | 30.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.57 ms | 0 | 1324.65 | 31.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.54 ms | 0 | 1343.87 | 30.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.54 ms | 0 | 1348.81 | 30.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.55 ms | 0 | 1341.08 | 30.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.53 ms | 0 | 1352.29 | 30.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.60 ms | 0 | 1292.29 | 32.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 652.25 us | 0 | 3179.12 | 13.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 653.75 us | 0 | 3171.88 | 13.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 691.08 us | 0 | 3000.51 | 13.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 669.13 us | 0 | 3098.94 | 13.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 658.61 us | 0 | 3148.46 | 13.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 674.61 us | 0 | 3073.78 | 13.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.00 ms | 0 | 2072.55 | 20.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 1.01 ms | 0 | 2053.25 | 20.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.88 ms | 1 | 534.11 | 77.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 3.92 ms | 1 | 529.39 | 78.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.92 ms | 1 | 529.29 | 78.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 3.92 ms | 1 | 529.61 | 78.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.87 ms | 1 | 535.87 | 77.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 3.95 ms | 1 | 524.49 | 79.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.94 ms | 1 | 525.72 | 78.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 3.92 ms | 1 | 528.40 | 78.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 4.25 ms | 2 | 488.24 | 84.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 4.24 ms | 2 | 488.86 | 84.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 4.17 ms | 2 | 497.06 | 83.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 4.21 ms | 2 | 492.10 | 84.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 689.19 us | 0 | 3008.75 | 13.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 670.97 us | 0 | 3090.45 | 13.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 676.28 us | 0 | 3066.16 | 13.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 653.56 us | 0 | 3172.78 | 13.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 669.26 us | 0 | 3098.36 | 13.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 672.54 us | 0 | 3083.22 | 13.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.00 ms | 0 | 2067.93 | 20.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 1.01 ms | 0 | 2054.03 | 20.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.94 ms | 1 | 526.24 | 78.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 3.90 ms | 1 | 531.80 | 77.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.89 ms | 1 | 533.72 | 77.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 3.94 ms | 1 | 526.11 | 78.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.93 ms | 1 | 528.06 | 78.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 3.91 ms | 1 | 529.74 | 78.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.97 ms | 1 | 522.69 | 79.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 3.92 ms | 1 | 528.34 | 78.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 4.18 ms | 2 | 495.65 | 83.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 4.31 ms | 2 | 480.93 | 86.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 4.22 ms | 2 | 491.68 | 84.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 4.25 ms | 2 | 488.36 | 84.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
