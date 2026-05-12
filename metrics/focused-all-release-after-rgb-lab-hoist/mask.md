# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold | fixed >= scalar threshold over luma source | R8 | R8 | Native | Native | 1920x1080 | 10 | 103.23 us | 0 | 20086.60 | 1.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | R8 | GREY | Native | Native | 1920x1080 | 10 | 65.35 us | 0 | 31729.71 | 653.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | R8 | Native | Native | 1920x1080 | 10 | 61.35 us | 0 | 33799.51 | 613.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | GREY | Native | Native | 1920x1080 | 10 | 66.24 us | 0 | 31304.82 | 662.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | R8 | Native | Native | 1920x1080 | 10 | 66.38 us | 0 | 31239.27 | 663.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | GREY | Native | Native | 1920x1080 | 10 | 77.14 us | 0 | 26882.04 | 771.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 121.27 us | 0 | 17099.46 | 1.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 151.17 us | 0 | 13717.19 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.55 ms | 0 | 1341.91 | 15.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.53 ms | 0 | 1358.68 | 15.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.52 ms | 0 | 1364.00 | 15.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.55 ms | 0 | 1334.79 | 15.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.57 ms | 0 | 1319.97 | 15.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.57 ms | 0 | 1319.96 | 15.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.60 ms | 0 | 1294.88 | 16.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.61 ms | 0 | 1291.67 | 16.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.48 ms | 0 | 1398.23 | 14.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.55 ms | 0 | 1334.48 | 15.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.49 ms | 0 | 1389.41 | 14.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 1.49 ms | 0 | 1392.21 | 14.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 694.23 us | 0 | 2986.89 | 6.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 693.21 us | 0 | 2991.29 | 6.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 693.78 us | 0 | 2988.83 | 6.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 679.05 us | 0 | 3053.67 | 6.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 695.67 us | 0 | 2980.71 | 6.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 697.07 us | 0 | 2974.75 | 6.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1967.46 | 10.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1980.53 | 10.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 517.89 | 40.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.67 | 39.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 517.92 | 40.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.93 ms | 1 | 527.15 | 39.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.68 | 39.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.91 ms | 1 | 529.80 | 39.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 531.93 | 38.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.92 ms | 1 | 529.26 | 39.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 472.32 | 43.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.27 ms | 2 | 485.59 | 42.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.36 ms | 2 | 475.85 | 43.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.26 ms | 2 | 487.16 | 42.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.29 ms | 1 | 629.59 | 32.94 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 3.26 ms | 1 | 635.85 | 32.61 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.25 ms | 1 | 638.00 | 32.50 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 3.27 ms | 1 | 633.23 | 32.75 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.18 ms | 1 | 651.29 | 31.84 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 639.51 | 32.43 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.25 ms | 1 | 638.24 | 32.49 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.27 ms | 1 | 633.76 | 32.72 ms | 3.75 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.13 ms | 2 | 404.31 | 51.29 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.13 ms | 2 | 404.11 | 51.31 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.09 ms | 2 | 407.74 | 50.86 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.17 ms | 2 | 401.46 | 51.65 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.23 | 51.94 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.16 ms | 2 | 402.11 | 51.57 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.12 ms | 2 | 405.00 | 51.20 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.11 ms | 2 | 406.07 | 51.07 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.17 ms | 2 | 401.42 | 51.66 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.21 ms | 2 | 397.67 | 52.14 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.14 ms | 2 | 403.64 | 51.37 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.15 ms | 2 | 402.27 | 51.55 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.08 ms | 2 | 341.31 | 60.75 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 6.09 ms | 2 | 340.69 | 60.87 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.14 ms | 2 | 337.52 | 61.44 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 6.19 ms | 2 | 335.26 | 61.85 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.14 ms | 2 | 337.50 | 61.44 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 6.09 ms | 2 | 340.56 | 60.89 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 461.15 | 44.97 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 461.22 | 44.96 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.73 ms | 2 | 361.86 | 57.30 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.73 ms | 2 | 361.77 | 57.32 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.78 ms | 2 | 358.99 | 57.76 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.88 ms | 2 | 352.50 | 58.83 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.84 ms | 2 | 354.95 | 58.42 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.81 ms | 2 | 356.71 | 58.13 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.83 ms | 2 | 355.78 | 58.28 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.78 ms | 2 | 358.67 | 57.81 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.94 ms | 2 | 349.21 | 59.38 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.79 ms | 2 | 358.06 | 57.91 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.84 ms | 2 | 355.11 | 58.39 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.77 ms | 2 | 359.24 | 57.72 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.76 ms | 4 | 212.37 | 97.64 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 9.72 ms | 4 | 213.30 | 97.21 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.82 ms | 4 | 211.22 | 98.17 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 9.80 ms | 4 | 211.53 | 98.03 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.83 ms | 4 | 210.85 | 98.35 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 9.91 ms | 4 | 209.22 | 99.11 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.20 ms | 4 | 203.24 | 102.03 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 10.22 ms | 4 | 202.85 | 102.22 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.78 ms | 5 | 176.07 | 117.77 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 11.75 ms | 5 | 176.53 | 117.47 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.60 ms | 5 | 178.82 | 115.96 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 11.85 ms | 5 | 174.92 | 118.55 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.81 ms | 5 | 175.54 | 118.13 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.68 | 116.70 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.57 | 116.77 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.11 | 117.08 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.57 ms | 6 | 164.97 | 125.70 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 11.88 ms | 5 | 174.53 | 118.81 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.29 ms | 5 | 168.76 | 122.87 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 12.35 ms | 5 | 167.85 | 123.54 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 717.99 us | 0 | 2888.06 | 7.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 723.68 us | 0 | 2865.35 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 719.77 us | 0 | 2880.92 | 7.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 729.38 us | 0 | 2842.98 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 712.42 us | 0 | 2910.66 | 7.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 692.22 us | 0 | 2995.60 | 6.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.10 ms | 0 | 1880.22 | 11.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1965.87 | 10.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.60 | 40.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.86 | 39.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.27 | 39.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.08 | 39.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.91 ms | 1 | 530.78 | 39.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.92 ms | 1 | 528.31 | 39.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.27 ms | 2 | 485.80 | 42.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.66 | 39.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.26 ms | 2 | 487.18 | 42.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 5.81 ms | 2 | 356.72 | 58.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.52 | 45.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.01 | 48.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.15 ms | 9 | 108.30 | 191.46 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 18.72 ms | 9 | 110.78 | 187.19 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 18.65 ms | 8 | 111.20 | 186.48 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 18.19 ms | 8 | 113.97 | 181.94 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 18.48 ms | 8 | 112.22 | 184.77 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 18.22 ms | 8 | 113.81 | 182.20 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 19.73 ms | 9 | 105.10 | 197.29 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 19.95 ms | 9 | 103.93 | 199.52 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 23.46 ms | 11 | 88.38 | 234.63 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 28.44 ms | 13 | 72.92 | 284.38 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.34 ms | 13 | 73.18 | 283.36 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 28.39 ms | 13 | 73.04 | 283.91 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.21 ms | 13 | 73.51 | 282.08 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 28.32 ms | 13 | 73.21 | 283.24 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.54 ms | 13 | 72.65 | 285.43 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 29.18 ms | 14 | 71.07 | 291.78 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 27.43 ms | 13 | 75.58 | 274.35 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 26.19 ms | 12 | 79.18 | 261.87 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 26.91 ms | 12 | 77.05 | 269.14 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 28.79 ms | 13 | 72.01 | 287.95 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 17.11 ms | 8 | 121.18 | 171.12 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 19.25 ms | 9 | 107.70 | 192.53 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 20.05 ms | 9 | 103.45 | 200.45 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 18.97 ms | 9 | 109.29 | 189.74 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 17.40 ms | 8 | 119.16 | 174.02 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 16.99 ms | 8 | 122.07 | 169.87 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 18.91 ms | 9 | 109.66 | 189.09 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 18.65 ms | 8 | 111.18 | 186.50 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 25.51 ms | 12 | 81.28 | 255.12 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 25.40 ms | 12 | 81.64 | 253.98 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 25.55 ms | 12 | 81.15 | 255.54 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 23.79 ms | 11 | 87.15 | 237.93 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 25.77 ms | 12 | 80.47 | 257.68 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 25.60 ms | 12 | 80.99 | 256.02 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 26.14 ms | 12 | 79.31 | 261.45 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 25.32 ms | 12 | 81.91 | 253.15 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 24.54 ms | 11 | 84.51 | 245.36 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 24.86 ms | 11 | 83.40 | 248.64 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 24.53 ms | 11 | 84.52 | 245.33 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 26.03 ms | 12 | 79.65 | 260.33 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 38.41 us | 0 | 53990.16 | 384.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | GREY | GREY | Native | n/a | 1920x1080 | 10 | 39.60 us | 0 | 52362.31 | 396.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1320.97 | 15.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | GREY | Native | n/a | 1920x1080 | 10 | 1.56 ms | 0 | 1329.47 | 15.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1322.81 | 15.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.55 ms | 0 | 1335.84 | 15.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.54 ms | 0 | 1350.28 | 15.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 1.56 ms | 0 | 1330.08 | 15.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.15 ms | 1 | 963.35 | 21.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1022.19 | 20.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.67 ms | 2 | 443.78 | 46.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.69 ms | 2 | 441.70 | 46.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.65 ms | 2 | 446.02 | 46.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.81 ms | 2 | 430.88 | 48.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.64 ms | 2 | 446.96 | 46.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.76 ms | 2 | 435.87 | 47.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.68 ms | 2 | 443.29 | 46.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.76 ms | 2 | 435.58 | 47.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.76 ms | 2 | 435.40 | 47.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.73 ms | 2 | 438.34 | 47.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.81 ms | 2 | 431.51 | 48.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 422.94 | 49.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 874.43 | 23.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | GREY | GREY | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 853.91 | 24.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | 3x3 rectangular binary morphology open | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.04 | 53.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | 3x3 rectangular binary morphology open | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.14 ms | 2 | 403.18 | 51.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | centered 3x3 ternary hit-or-miss transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.83 ms | 1 | 541.27 | 38.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | centered 3x3 ternary hit-or-miss transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 3.73 ms | 1 | 555.85 | 37.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative geodesic morphological reconstruction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.73 ms | 1 | 759.60 | 27.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative geodesic morphological reconstruction | GREY | GREY | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 778.52 | 26.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | run-length connected component labeling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1029.87 | 20.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | run-length connected component labeling | GREY | GREY | Native | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1027.62 | 20.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 10 | 354.79 us | 0 | 5844.58 | 3.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 10 | 355.37 us | 0 | 5835.00 | 3.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.28 ms | 0 | 1618.28 | 12.81 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1684.65 | 12.31 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | run-length 4-connected border component removal | R8 | R8 | Native | n/a | 1920x1080 | 10 | 523.73 us | 0 | 3959.29 | 5.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | run-length 4-connected border component removal | GREY | GREY | Native | n/a | 1920x1080 | 10 | 505.45 us | 0 | 4102.47 | 5.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.25 ms | 3 | 331.66 | 62.52 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.88 ms | 2 | 352.58 | 58.81 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.52 ms | 1 | 821.73 | 25.23 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | GREY | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 838.69 | 24.72 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 830.88 | 24.96 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | GREY | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 833.42 | 24.88 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 834.06 | 24.86 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | GREY | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 838.17 | 24.74 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.32 ms | 1 | 895.49 | 23.16 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 849.86 | 24.40 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.28 ms | 1 | 911.01 | 22.76 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.99 ms | 1 | 693.10 | 29.92 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 711.60 | 29.14 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.30 ms | 1 | 902.67 | 22.97 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.19 ms | 1 | 945.05 | 21.94 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.16 ms | 1 | 958.46 | 21.63 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.20 ms | 1 | 943.99 | 21.97 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.36 ms | 1 | 880.09 | 23.56 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 881.13 | 23.53 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.00 | 23.43 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1004.62 | 20.64 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.15 ms | 1 | 964.73 | 21.49 ms | 1.99 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | two-pass city-block L1 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.29 ms | 3 | 284.59 | 72.86 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | two-pass city-block L1 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 7.20 ms | 3 | 288.02 | 72.00 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.22 ms | 3 | 287.37 | 72.16 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 7.34 ms | 3 | 282.61 | 73.37 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 10 | 25.86 ms | 12 | 80.19 | 258.59 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 10 | 25.04 ms | 12 | 82.80 | 250.43 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | run-length component max-area foreground cleanup | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 524.50 | 39.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | run-length component max-area foreground cleanup | GREY | GREY | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.86 | 39.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.70 ms | 2 | 441.39 | 46.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | GREY | GREY | Native | n/a | 1920x1080 | 10 | 4.79 ms | 2 | 432.64 | 47.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 23.99 ms | 11 | 86.45 | 239.87 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 24.24 ms | 11 | 85.55 | 242.38 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image 3x3 majority filter | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.29 ms | 3 | 284.54 | 72.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image 3x3 majority filter | GREY | GREY | Native | n/a | 1920x1080 | 10 | 6.91 ms | 3 | 300.18 | 69.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.44 ms | 3 | 278.64 | 74.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | GREY | GREY | Native | n/a | 1920x1080 | 10 | 7.33 ms | 3 | 283.05 | 73.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1077.99 ms | 519 | 1.92 | 10779.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1067.49 ms | 514 | 1.94 | 10674.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 811.67 ms | 391 | 2.55 | 8116.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 10 | 799.22 ms | 385 | 2.59 | 7992.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | 3x3 rectangular morphological-gradient mask gate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.42 | 48.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | 3x3 rectangular morphological-gradient mask gate | GREY | GREY | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 419.27 | 49.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 60.77 us | 0 | 34121.54 | 607.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 71.08 us | 0 | 29174.82 | 710.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | R8 | R8 | Native | n/a | 1920x1080 | 10 | 37.31 us | 0 | 55579.08 | 373.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | GREY | GREY | Native | n/a | 1920x1080 | 10 | 43.11 us | 0 | 48104.67 | 431.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1064.72 | 19.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1070.30 | 19.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
