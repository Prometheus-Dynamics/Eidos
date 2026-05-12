# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold | fixed >= scalar threshold over luma source | R8 | R8 | Native | Native | 1920x1080 | 60 | 55.84 us | 0 | 37134.67 | 3.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | R8 | GREY | Native | Native | 1920x1080 | 60 | 60.14 us | 0 | 34479.55 | 3.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | R8 | Native | Native | 1920x1080 | 60 | 52.52 us | 0 | 39483.61 | 3.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | GREY | Native | Native | 1920x1080 | 60 | 56.75 us | 0 | 36537.28 | 3.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | R8 | Native | Native | 1920x1080 | 60 | 67.20 us | 0 | 30856.22 | 4.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | GREY | Native | Native | 1920x1080 | 60 | 54.98 us | 0 | 37716.90 | 3.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 81.97 us | 0 | 25295.52 | 4.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 79.87 us | 0 | 25961.21 | 4.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.53 ms | 0 | 1352.16 | 92.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.54 ms | 0 | 1348.34 | 92.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.59 ms | 0 | 1304.12 | 95.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.57 ms | 0 | 1324.12 | 93.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.54 ms | 0 | 1348.88 | 92.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.50 ms | 0 | 1385.09 | 89.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.52 ms | 0 | 1363.25 | 91.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.50 ms | 0 | 1383.80 | 89.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.55 ms | 0 | 1341.40 | 92.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.55 ms | 0 | 1339.37 | 92.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.50 ms | 0 | 1379.79 | 90.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.54 ms | 0 | 1347.28 | 92.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | R8 | Native | n/a | 1920x1080 | 60 | 674.13 us | 0 | 3075.97 | 40.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | GREY | Native | n/a | 1920x1080 | 60 | 677.23 us | 0 | 3061.90 | 40.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | R8 | Native | n/a | 1920x1080 | 60 | 678.04 us | 0 | 3058.20 | 40.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | GREY | Native | n/a | 1920x1080 | 60 | 672.60 us | 0 | 3082.98 | 40.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 685.81 us | 0 | 3023.56 | 41.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | GREY | Native | n/a | 1920x1080 | 60 | 673.27 us | 0 | 3079.90 | 40.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.00 ms | 0 | 2066.73 | 60.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 1.00 ms | 0 | 2069.37 | 60.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.94 ms | 1 | 526.74 | 236.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 3.90 ms | 1 | 532.29 | 233.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.88 ms | 1 | 534.44 | 232.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 3.88 ms | 1 | 534.91 | 232.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.84 ms | 1 | 540.67 | 230.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 3.91 ms | 1 | 530.50 | 234.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.86 ms | 1 | 537.39 | 231.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 3.97 ms | 1 | 522.87 | 237.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.17 ms | 2 | 497.52 | 250.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.34 ms | 2 | 477.49 | 260.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.20 ms | 2 | 493.68 | 252.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.13 ms | 1 | 502.61 | 247.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 60 | 3.14 ms | 1 | 659.91 | 188.53 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 60 | 3.16 ms | 1 | 655.63 | 189.77 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 60 | 3.15 ms | 1 | 658.10 | 189.05 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 60 | 3.15 ms | 1 | 657.58 | 189.20 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 3.14 ms | 1 | 661.39 | 188.11 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 60 | 3.15 ms | 1 | 658.69 | 188.88 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.35 ms | 1 | 619.46 | 200.85 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 3.24 ms | 1 | 640.74 | 194.17 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.16 ms | 2 | 401.87 | 309.60 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 5.07 ms | 2 | 408.98 | 304.21 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.11 ms | 2 | 405.82 | 306.58 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 5.14 ms | 2 | 403.23 | 308.55 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.15 ms | 2 | 402.64 | 309.00 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 5.07 ms | 2 | 408.98 | 304.21 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.12 ms | 2 | 405.32 | 306.96 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 5.14 ms | 2 | 403.71 | 308.18 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.13 ms | 2 | 403.97 | 307.99 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 5.24 ms | 2 | 395.83 | 314.32 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.22 ms | 2 | 397.56 | 312.95 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 5.10 ms | 2 | 406.66 | 305.95 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 60 | 6.20 ms | 2 | 334.59 | 371.84 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 60 | 6.27 ms | 3 | 330.92 | 375.97 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 60 | 6.25 ms | 3 | 331.91 | 374.85 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 60 | 6.11 ms | 2 | 339.28 | 366.71 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 6.16 ms | 2 | 336.58 | 369.64 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 60 | 6.28 ms | 3 | 330.15 | 376.85 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.53 ms | 2 | 457.60 | 271.89 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.49 ms | 2 | 461.59 | 269.54 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.56 ms | 2 | 454.90 | 273.50 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.66 ms | 2 | 444.59 | 279.84 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.55 ms | 2 | 455.42 | 273.19 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.62 ms | 2 | 448.80 | 277.22 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.58 ms | 2 | 452.80 | 274.77 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.64 ms | 2 | 447.19 | 278.22 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.65 ms | 2 | 446.15 | 278.86 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.56 ms | 2 | 455.22 | 273.31 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.66 ms | 2 | 444.70 | 279.78 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.56 ms | 2 | 454.97 | 273.46 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.61 ms | 2 | 449.66 | 276.69 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.58 ms | 2 | 453.18 | 274.54 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | R8 | Native | n/a | 1920x1080 | 60 | 9.65 ms | 4 | 214.81 | 579.20 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | GREY | Native | n/a | 1920x1080 | 60 | 9.70 ms | 4 | 213.86 | 581.78 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | R8 | Native | n/a | 1920x1080 | 60 | 9.64 ms | 4 | 215.13 | 578.34 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | GREY | Native | n/a | 1920x1080 | 60 | 9.79 ms | 4 | 211.77 | 587.50 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 9.74 ms | 4 | 212.90 | 584.40 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | GREY | Native | n/a | 1920x1080 | 60 | 9.56 ms | 4 | 216.94 | 573.50 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 10.06 ms | 4 | 206.15 | 603.53 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 10.03 ms | 4 | 206.75 | 601.77 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.04 ms | 5 | 172.17 | 722.64 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 11.60 ms | 5 | 178.75 | 696.02 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 11.76 ms | 5 | 176.35 | 705.50 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 11.66 ms | 5 | 177.78 | 699.82 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 11.58 ms | 5 | 179.14 | 694.52 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 11.52 ms | 5 | 179.97 | 691.32 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 11.89 ms | 5 | 174.46 | 713.15 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 11.74 ms | 5 | 176.65 | 704.31 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.02 ms | 5 | 172.48 | 721.34 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 11.77 ms | 5 | 176.24 | 705.93 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 11.69 ms | 5 | 177.40 | 701.35 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 11.62 ms | 5 | 178.45 | 697.21 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | R8 | Native | n/a | 1920x1080 | 60 | 682.72 us | 0 | 3037.25 | 40.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | GREY | Native | n/a | 1920x1080 | 60 | 683.71 us | 0 | 3032.89 | 41.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | R8 | Native | n/a | 1920x1080 | 60 | 680.39 us | 0 | 3047.65 | 40.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | GREY | Native | n/a | 1920x1080 | 60 | 674.26 us | 0 | 3075.35 | 40.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 676.58 us | 0 | 3064.84 | 40.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | GREY | Native | n/a | 1920x1080 | 60 | 679.06 us | 0 | 3053.65 | 40.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.01 ms | 0 | 2059.18 | 60.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 1.01 ms | 0 | 2046.30 | 60.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.92 ms | 1 | 528.68 | 235.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 3.95 ms | 1 | 524.80 | 237.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.89 ms | 1 | 533.13 | 233.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 3.90 ms | 1 | 531.22 | 234.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.84 ms | 1 | 539.96 | 230.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 3.84 ms | 1 | 540.27 | 230.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.85 ms | 1 | 539.22 | 230.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 3.84 ms | 1 | 540.30 | 230.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.24 ms | 2 | 488.95 | 254.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.25 ms | 2 | 487.39 | 255.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.12 ms | 1 | 502.80 | 247.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.20 ms | 2 | 494.20 | 251.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 60 | 17.79 ms | 8 | 116.56 | 1067.42 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 60 | 17.77 ms | 8 | 116.71 | 1066.04 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 60 | 17.73 ms | 8 | 116.93 | 1064.00 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 60 | 18.53 ms | 8 | 111.92 | 1111.65 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 17.74 ms | 8 | 116.89 | 1064.40 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 60 | 17.68 ms | 8 | 117.31 | 1060.60 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 18.86 ms | 9 | 109.94 | 1131.65 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 18.84 ms | 9 | 110.06 | 1130.41 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 25.42 ms | 12 | 81.59 | 1524.92 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 24.66 ms | 11 | 84.09 | 1479.54 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 23.98 ms | 11 | 86.49 | 1438.50 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 23.44 ms | 11 | 88.48 | 1406.18 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 25.93 ms | 12 | 79.96 | 1555.99 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 23.11 ms | 11 | 89.74 | 1386.43 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 24.50 ms | 11 | 84.64 | 1469.92 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 23.30 ms | 11 | 89.00 | 1397.87 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 23.49 ms | 11 | 88.26 | 1409.64 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 22.40 ms | 10 | 92.56 | 1344.12 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 23.94 ms | 11 | 86.61 | 1436.57 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 24.94 ms | 12 | 83.14 | 1496.41 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 60 | 16.18 ms | 7 | 128.19 | 970.54 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 60 | 16.08 ms | 7 | 128.96 | 964.75 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 60 | 16.23 ms | 7 | 127.78 | 973.66 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 60 | 16.19 ms | 7 | 128.10 | 971.22 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 16.22 ms | 7 | 127.86 | 973.09 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 60 | 16.37 ms | 7 | 126.70 | 982.00 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 17.84 ms | 8 | 116.22 | 1070.50 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 17.71 ms | 8 | 117.11 | 1062.39 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 24.19 ms | 11 | 85.73 | 1451.28 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 24.35 ms | 11 | 85.15 | 1461.20 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 22.92 ms | 11 | 90.49 | 1374.95 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 21.06 ms | 10 | 98.47 | 1263.48 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 23.46 ms | 11 | 88.37 | 1407.83 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 22.49 ms | 10 | 92.19 | 1349.60 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 22.73 ms | 10 | 91.22 | 1363.91 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 23.02 ms | 11 | 90.07 | 1381.34 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 23.26 ms | 11 | 89.16 | 1395.45 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 22.60 ms | 10 | 91.73 | 1356.25 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 20.84 ms | 10 | 99.51 | 1250.29 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 21.31 ms | 10 | 97.31 | 1278.54 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | R8 | R8 | Native | n/a | 1920x1080 | 60 | 30.77 us | 0 | 67388.13 | 1.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | GREY | GREY | Native | n/a | 1920x1080 | 60 | 30.07 us | 0 | 68968.27 | 1.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.52 ms | 0 | 1364.79 | 91.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | GREY | Native | n/a | 1920x1080 | 60 | 1.54 ms | 0 | 1343.21 | 92.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | R8 | Native | n/a | 1920x1080 | 60 | 1.55 ms | 0 | 1338.36 | 92.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | GREY | Native | n/a | 1920x1080 | 60 | 1.56 ms | 0 | 1328.34 | 93.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 1.52 ms | 0 | 1366.30 | 91.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | GREY | Native | n/a | 1920x1080 | 60 | 1.52 ms | 0 | 1361.16 | 91.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.82 ms | 0 | 1141.67 | 108.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 1.81 ms | 0 | 1147.36 | 108.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.60 ms | 2 | 450.67 | 276.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.66 ms | 2 | 445.06 | 279.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.61 ms | 2 | 450.25 | 276.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.63 ms | 2 | 447.99 | 277.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.62 ms | 2 | 448.86 | 277.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.63 ms | 2 | 447.42 | 278.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.61 ms | 2 | 449.87 | 276.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.62 ms | 2 | 448.58 | 277.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.62 ms | 2 | 448.70 | 277.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.66 ms | 2 | 445.18 | 279.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.62 ms | 2 | 448.89 | 277.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 4.60 ms | 2 | 450.46 | 276.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | R8 | R8 | Native | n/a | 1920x1080 | 60 | 2.32 ms | 1 | 893.72 | 139.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | GREY | GREY | Native | n/a | 1920x1080 | 60 | 2.31 ms | 1 | 898.27 | 138.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | 3x3 rectangular binary morphology open | R8 | R8 | Native | n/a | 1920x1080 | 60 | 5.04 ms | 2 | 411.37 | 302.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | 3x3 rectangular binary morphology open | GREY | GREY | Native | n/a | 1920x1080 | 60 | 5.07 ms | 2 | 408.64 | 304.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | centered 3x3 ternary hit-or-miss transform | R8 | R8 | Native | n/a | 1920x1080 | 60 | 3.32 ms | 1 | 624.14 | 199.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | centered 3x3 ternary hit-or-miss transform | GREY | GREY | Native | n/a | 1920x1080 | 60 | 3.24 ms | 1 | 640.55 | 194.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative geodesic morphological reconstruction | R8 | R8 | Native | n/a | 1920x1080 | 60 | 2.45 ms | 1 | 847.63 | 146.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative geodesic morphological reconstruction | GREY | GREY | Native | n/a | 1920x1080 | 60 | 2.57 ms | 1 | 806.41 | 154.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | run-length connected component labeling | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.88 ms | 0 | 1100.38 | 113.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | run-length connected component labeling | GREY | GREY | Native | n/a | 1920x1080 | 60 | 1.89 ms | 0 | 1099.73 | 113.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 60 | 297.21 us | 0 | 6976.86 | 17.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 60 | 302.21 us | 0 | 6861.36 | 18.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | R8 | R8 | Native | n/a | 1920x1080 | 60 | 970.16 us | 0 | 2137.38 | 58.21 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | GREY | GREY | Native | n/a | 1920x1080 | 60 | 975.35 us | 0 | 2126.01 | 58.52 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | run-length 4-connected border component removal | R8 | R8 | Native | n/a | 1920x1080 | 60 | 466.22 us | 0 | 4447.67 | 27.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | run-length 4-connected border component removal | GREY | GREY | Native | n/a | 1920x1080 | 60 | 467.31 us | 0 | 4437.28 | 28.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 60 | 5.63 ms | 2 | 368.32 | 337.80 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 60 | 5.62 ms | 2 | 368.72 | 337.42 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | R8 | Native | n/a | 1920x1080 | 60 | 2.39 ms | 1 | 866.12 | 143.65 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | GREY | Native | n/a | 1920x1080 | 60 | 2.47 ms | 1 | 839.56 | 148.19 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | R8 | Native | n/a | 1920x1080 | 60 | 2.40 ms | 1 | 863.67 | 144.06 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | GREY | Native | n/a | 1920x1080 | 60 | 2.46 ms | 1 | 844.06 | 147.40 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 2.46 ms | 1 | 844.57 | 147.31 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | GREY | Native | n/a | 1920x1080 | 60 | 2.44 ms | 1 | 848.64 | 146.61 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.17 ms | 1 | 954.08 | 130.40 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 2.16 ms | 1 | 962.04 | 129.32 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.12 ms | 1 | 979.99 | 126.96 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 2.16 ms | 1 | 959.58 | 129.66 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.06 ms | 0 | 1005.21 | 123.77 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 2.05 ms | 0 | 1012.44 | 122.89 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.04 ms | 0 | 1014.84 | 122.60 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 2.13 ms | 1 | 972.74 | 127.90 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.06 ms | 0 | 1007.08 | 123.54 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 2.06 ms | 0 | 1006.81 | 123.57 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.00 ms | 0 | 1035.16 | 120.19 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 2.00 ms | 0 | 1038.45 | 119.81 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.01 ms | 0 | 1029.47 | 120.85 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 60 | 2.05 ms | 0 | 1011.73 | 122.97 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | two-pass city-block L1 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 60 | 6.67 ms | 3 | 310.97 | 400.09 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | two-pass city-block L1 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 60 | 6.72 ms | 3 | 308.49 | 403.31 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | R8 | R8 | Native | n/a | 1920x1080 | 60 | 6.68 ms | 3 | 310.50 | 400.70 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | GREY | GREY | Native | n/a | 1920x1080 | 60 | 6.76 ms | 3 | 306.57 | 405.83 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 60 | 23.88 ms | 11 | 86.85 | 1432.55 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 60 | 24.05 ms | 11 | 86.23 | 1442.90 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | run-length component max-area foreground cleanup | R8 | R8 | Native | n/a | 1920x1080 | 60 | 4.23 ms | 2 | 490.02 | 253.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | run-length component max-area foreground cleanup | GREY | GREY | Native | n/a | 1920x1080 | 60 | 4.23 ms | 2 | 490.63 | 253.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | R8 | R8 | Native | n/a | 1920x1080 | 60 | 4.51 ms | 2 | 459.92 | 270.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | GREY | GREY | Native | n/a | 1920x1080 | 60 | 4.74 ms | 2 | 437.64 | 284.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold | R8 | R8 | Native | n/a | 1920x1080 | 60 | 22.64 ms | 10 | 91.58 | 1358.58 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold | GREY | GREY | Native | n/a | 1920x1080 | 60 | 22.75 ms | 10 | 91.16 | 1364.84 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image 3x3 majority filter | R8 | R8 | Native | n/a | 1920x1080 | 60 | 6.39 ms | 3 | 324.28 | 383.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image 3x3 majority filter | GREY | GREY | Native | n/a | 1920x1080 | 60 | 6.41 ms | 3 | 323.68 | 384.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | R8 | R8 | Native | n/a | 1920x1080 | 60 | 6.89 ms | 3 | 301.01 | 413.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | GREY | GREY | Native | n/a | 1920x1080 | 60 | 6.95 ms | 3 | 298.56 | 416.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1079.06 ms | 520 | 1.92 | 64743.52 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 60 | 1094.34 ms | 527 | 1.89 | 65660.19 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 60 | 716.22 ms | 345 | 2.90 | 42972.96 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 60 | 716.31 ms | 345 | 2.89 | 42978.39 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | 3x3 rectangular morphological-gradient mask gate | R8 | R8 | Native | n/a | 1920x1080 | 60 | 4.50 ms | 2 | 461.22 | 269.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | 3x3 rectangular morphological-gradient mask gate | GREY | GREY | Native | n/a | 1920x1080 | 60 | 4.62 ms | 2 | 448.41 | 277.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | R8 | R8 | Native | n/a | 1920x1080 | 60 | 41.52 us | 0 | 49940.99 | 2.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | GREY | GREY | Native | n/a | 1920x1080 | 60 | 42.50 us | 0 | 48789.44 | 2.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | R8 | R8 | Native | n/a | 1920x1080 | 60 | 25.38 us | 0 | 81718.23 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | GREY | GREY | Native | n/a | 1920x1080 | 60 | 24.62 us | 0 | 84237.89 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.91 ms | 0 | 1085.41 | 114.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | GREY | GREY | Native | n/a | 1920x1080 | 60 | 1.90 ms | 0 | 1090.91 | 114.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
