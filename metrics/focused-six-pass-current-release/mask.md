# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold | fixed >= scalar threshold over luma source | R8 | R8 | Native | Native | 1920x1080 | 10 | 102.31 us | 0 | 20266.82 | 1.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | R8 | GREY | Native | Native | 1920x1080 | 10 | 79.52 us | 0 | 26077.77 | 795.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | R8 | Native | Native | 1920x1080 | 10 | 83.59 us | 0 | 24807.39 | 835.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | GREY | Native | Native | 1920x1080 | 10 | 67.48 us | 0 | 30730.47 | 674.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | R8 | Native | Native | 1920x1080 | 10 | 57.38 us | 0 | 36138.03 | 573.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | GREY | Native | Native | 1920x1080 | 10 | 55.71 us | 0 | 37221.99 | 557.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 92.19 us | 0 | 22491.70 | 921.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 97.91 us | 0 | 21179.28 | 979.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.49 ms | 0 | 1393.37 | 14.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.70 ms | 0 | 1218.52 | 17.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.53 ms | 0 | 1354.40 | 15.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.52 ms | 0 | 1366.19 | 15.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.58 ms | 0 | 1314.78 | 15.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.58 ms | 0 | 1314.48 | 15.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.56 ms | 0 | 1330.24 | 15.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.54 ms | 0 | 1346.96 | 15.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.54 ms | 0 | 1350.65 | 15.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.55 ms | 0 | 1336.50 | 15.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.54 ms | 0 | 1346.48 | 15.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.58 ms | 0 | 1310.72 | 15.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 783.19 us | 0 | 2647.64 | 7.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 898.63 us | 0 | 2307.51 | 8.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 783.20 us | 0 | 2647.59 | 7.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 756.32 us | 0 | 2741.70 | 7.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 816.60 us | 0 | 2539.30 | 8.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 769.88 us | 0 | 2693.40 | 7.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1966.99 | 10.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1969.72 | 10.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.30 | 40.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.51 | 40.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 504.26 | 41.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.18 ms | 2 | 496.60 | 41.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.17 ms | 2 | 497.01 | 41.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.29 ms | 2 | 483.69 | 42.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.29 | 39.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.43 | 39.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.29 ms | 2 | 482.82 | 42.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.24 ms | 2 | 488.91 | 42.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.20 ms | 2 | 493.73 | 42.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.22 ms | 2 | 491.50 | 42.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.16 ms | 1 | 656.09 | 31.61 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 640.98 | 32.35 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.33 ms | 1 | 621.96 | 33.34 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 3.41 ms | 1 | 607.39 | 34.14 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.23 ms | 1 | 641.02 | 32.35 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 3.23 ms | 1 | 642.67 | 32.27 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.27 ms | 1 | 633.20 | 32.75 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.25 ms | 1 | 638.20 | 32.49 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.09 ms | 2 | 407.36 | 50.90 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.24 ms | 2 | 395.62 | 52.41 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.99 | 53.58 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.41 | 52.05 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.58 ms | 2 | 371.60 | 55.80 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.41 ms | 2 | 383.62 | 54.05 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.18 ms | 2 | 400.27 | 51.81 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 390.88 | 53.05 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 386.40 | 53.66 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.45 ms | 2 | 380.34 | 54.52 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.24 ms | 2 | 395.86 | 52.38 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.25 ms | 2 | 395.01 | 52.50 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.25 ms | 3 | 332.02 | 62.45 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 6.11 ms | 2 | 339.44 | 61.09 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.14 ms | 2 | 337.85 | 61.38 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 6.20 ms | 2 | 334.52 | 61.99 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.14 ms | 2 | 337.78 | 61.39 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 6.13 ms | 2 | 338.05 | 61.34 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.79 ms | 2 | 433.09 | 47.88 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.77 ms | 2 | 434.86 | 47.68 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.31 ms | 3 | 328.39 | 63.14 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 6.12 ms | 2 | 338.56 | 61.25 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.00 ms | 2 | 345.33 | 60.05 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 6.08 ms | 2 | 341.12 | 60.79 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.10 ms | 2 | 339.86 | 61.01 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 6.09 ms | 2 | 340.75 | 60.85 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.19 ms | 2 | 334.85 | 61.93 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 6.02 ms | 2 | 344.44 | 60.20 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.17 ms | 2 | 335.94 | 61.73 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 6.06 ms | 2 | 342.46 | 60.55 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.16 ms | 2 | 336.48 | 61.63 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 6.08 ms | 2 | 341.08 | 60.80 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.88 ms | 4 | 209.84 | 98.82 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 9.55 ms | 4 | 217.18 | 95.48 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.58 ms | 4 | 216.54 | 95.76 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 9.48 ms | 4 | 218.81 | 94.77 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.66 ms | 4 | 214.71 | 96.58 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 9.86 ms | 4 | 210.30 | 98.60 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.75 ms | 5 | 192.87 | 107.51 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 10.57 ms | 5 | 196.24 | 105.67 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.48 | 116.83 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 11.48 ms | 5 | 180.68 | 114.77 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.46 ms | 5 | 180.98 | 114.58 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 11.47 ms | 5 | 180.73 | 114.74 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.45 ms | 5 | 181.17 | 114.46 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 11.48 ms | 5 | 180.70 | 114.75 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.39 ms | 5 | 182.06 | 113.90 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.42 | 116.87 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.32 | 116.94 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.65 | 116.72 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.54 ms | 5 | 179.63 | 115.44 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.34 | 116.93 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 724.44 us | 0 | 2862.34 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 725.80 us | 0 | 2856.97 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 723.63 us | 0 | 2865.55 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 735.10 us | 0 | 2820.83 | 7.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 735.76 us | 0 | 2818.29 | 7.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 740.21 us | 0 | 2801.38 | 7.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.03 ms | 0 | 2016.18 | 10.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 1.26 ms | 0 | 1651.42 | 12.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 531.78 | 38.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.92 | 39.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.47 | 39.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.33 | 39.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.49 | 39.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.56 | 39.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.43 | 39.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.22 ms | 2 | 491.82 | 42.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 481.14 | 43.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.33 ms | 2 | 478.51 | 43.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.42 ms | 2 | 468.90 | 44.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.43 ms | 2 | 468.41 | 44.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 18.08 ms | 8 | 114.72 | 180.75 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 17.78 ms | 8 | 116.63 | 177.79 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 17.70 ms | 8 | 117.12 | 177.04 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 17.89 ms | 8 | 115.89 | 178.92 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 17.63 ms | 8 | 117.63 | 176.28 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 17.52 ms | 8 | 118.34 | 175.23 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 19.20 ms | 9 | 108.02 | 191.97 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 19.26 ms | 9 | 107.67 | 192.58 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 25.12 ms | 12 | 82.54 | 251.22 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 27.10 ms | 13 | 76.51 | 271.04 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 27.81 ms | 13 | 74.57 | 278.07 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 29.07 ms | 14 | 71.33 | 290.71 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.57 ms | 13 | 72.57 | 285.75 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 28.66 ms | 13 | 72.36 | 286.56 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.99 ms | 13 | 71.52 | 289.94 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 26.97 ms | 13 | 76.87 | 269.74 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 23.34 ms | 11 | 88.86 | 233.37 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 23.04 ms | 11 | 90.02 | 230.35 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.70 ms | 13 | 72.26 | 286.97 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 26.51 ms | 12 | 78.22 | 265.11 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 16.88 ms | 8 | 122.87 | 168.76 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 16.56 ms | 7 | 125.21 | 165.61 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 16.72 ms | 8 | 124.00 | 167.23 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 16.50 ms | 7 | 125.69 | 164.98 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 17.01 ms | 8 | 121.94 | 170.05 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 16.89 ms | 8 | 122.77 | 168.90 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 18.62 ms | 8 | 111.34 | 186.24 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 19.21 ms | 9 | 107.94 | 192.11 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 25.13 ms | 12 | 82.51 | 251.32 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 24.35 ms | 11 | 85.14 | 243.55 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 24.86 ms | 11 | 83.41 | 248.61 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 24.21 ms | 11 | 85.64 | 242.13 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 23.66 ms | 11 | 87.65 | 236.57 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 24.64 ms | 11 | 84.14 | 246.44 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 25.17 ms | 12 | 82.38 | 251.71 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 25.21 ms | 12 | 82.26 | 252.07 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 25.07 ms | 12 | 82.72 | 250.67 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 25.09 ms | 12 | 82.63 | 250.94 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 23.03 ms | 11 | 90.04 | 230.30 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 24.70 ms | 11 | 83.96 | 246.98 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 30.57 us | 0 | 67835.65 | 305.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | GREY | GREY | Native | n/a | 1920x1080 | 10 | 29.64 us | 0 | 69952.43 | 296.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.54 ms | 0 | 1345.84 | 15.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 1.58 ms | 0 | 1310.58 | 15.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.54 ms | 0 | 1348.29 | 15.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.53 ms | 0 | 1353.68 | 15.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.55 ms | 0 | 1341.32 | 15.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 1.58 ms | 0 | 1315.01 | 15.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1111.96 | 18.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1102.03 | 18.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.42 ms | 2 | 468.96 | 44.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 469.68 | 44.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.66 ms | 2 | 444.76 | 46.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.42 ms | 2 | 468.91 | 44.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.26 | 45.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 461.11 | 44.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.28 | 45.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 460.25 | 45.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 465.75 | 44.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 462.08 | 44.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.43 | 44.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.36 ms | 2 | 476.06 | 43.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 847.35 | 24.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | GREY | GREY | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 874.33 | 23.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | 3x3 rectangular binary morphology open | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.64 | 52.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | 3x3 rectangular binary morphology open | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.14 ms | 2 | 403.25 | 51.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | centered 3x3 ternary hit-or-miss transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.64 ms | 2 | 447.34 | 46.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | centered 3x3 ternary hit-or-miss transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 4.63 ms | 2 | 447.90 | 46.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative geodesic morphological reconstruction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 884.55 | 23.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative geodesic morphological reconstruction | GREY | GREY | Native | n/a | 1920x1080 | 10 | 2.33 ms | 1 | 891.03 | 23.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | run-length connected component labeling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1058.00 | 19.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | run-length connected component labeling | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1075.15 | 19.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 10 | 298.54 us | 0 | 6945.85 | 2.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 10 | 298.17 us | 0 | 6954.38 | 2.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 992.12 us | 0 | 2090.08 | 9.92 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | GREY | GREY | Native | n/a | 1920x1080 | 10 | 985.49 us | 0 | 2104.14 | 9.85 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | run-length 4-connected border component removal | R8 | R8 | Native | n/a | 1920x1080 | 10 | 506.47 us | 0 | 4094.21 | 5.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | run-length 4-connected border component removal | GREY | GREY | Native | n/a | 1920x1080 | 10 | 490.93 us | 0 | 4223.79 | 4.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.50 ms | 2 | 377.34 | 54.95 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.48 | 53.10 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 845.52 | 24.52 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | GREY | Native | n/a | 1920x1080 | 10 | 2.65 ms | 1 | 782.55 | 26.50 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.53 ms | 1 | 820.01 | 25.29 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | GREY | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 840.90 | 24.66 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 836.10 | 24.80 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 836.37 | 24.79 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.26 ms | 1 | 918.23 | 22.58 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.26 ms | 1 | 919.16 | 22.56 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.12 ms | 1 | 978.79 | 21.19 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.11 ms | 1 | 982.69 | 21.10 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.13 ms | 1 | 971.90 | 21.34 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.15 ms | 1 | 962.28 | 21.55 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.15 ms | 1 | 966.02 | 21.47 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.12 ms | 1 | 978.41 | 21.19 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.10 ms | 1 | 986.91 | 21.01 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.10 ms | 1 | 986.16 | 21.03 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 997.03 | 20.80 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1002.80 | 20.68 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1005.84 | 20.62 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1010.14 | 20.53 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | two-pass city-block L1 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.76 ms | 3 | 306.94 | 67.56 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | two-pass city-block L1 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 6.80 ms | 3 | 304.84 | 68.02 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.43 | 69.72 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 7.11 ms | 3 | 291.65 | 71.10 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 10 | 24.85 ms | 11 | 83.45 | 248.48 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 10 | 25.32 ms | 12 | 81.89 | 253.23 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | run-length component max-area foreground cleanup | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.57 | 39.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | run-length component max-area foreground cleanup | GREY | GREY | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.73 | 38.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.65 ms | 2 | 445.70 | 46.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | GREY | GREY | Native | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 425.69 | 48.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 23.78 ms | 11 | 87.21 | 237.78 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 23.31 ms | 11 | 88.95 | 233.11 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image 3x3 majority filter | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.79 ms | 3 | 305.36 | 67.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image 3x3 majority filter | GREY | GREY | Native | n/a | 1920x1080 | 10 | 6.80 ms | 3 | 305.02 | 67.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 309.07 | 67.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | GREY | GREY | Native | n/a | 1920x1080 | 10 | 6.62 ms | 3 | 313.42 | 66.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1031.35 ms | 497 | 2.01 | 10313.50 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1028.57 ms | 496 | 2.02 | 10285.67 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 593.90 ms | 286 | 3.49 | 5939.00 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 10 | 608.09 ms | 293 | 3.41 | 6080.85 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | 3x3 rectangular morphological-gradient mask gate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.55 ms | 2 | 455.72 | 45.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | 3x3 rectangular morphological-gradient mask gate | GREY | GREY | Native | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 451.83 | 45.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 81.24 us | 0 | 25525.31 | 812.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 71.83 us | 0 | 28867.36 | 718.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | R8 | R8 | Native | n/a | 1920x1080 | 10 | 27.47 us | 0 | 75483.24 | 274.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | GREY | GREY | Native | n/a | 1920x1080 | 10 | 26.97 us | 0 | 76888.28 | 269.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1044.39 | 19.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | GREY | GREY | Native | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1034.76 | 20.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
