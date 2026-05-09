# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold | fixed >= scalar threshold over luma source | R8 | R8 | Native | Native | 1920x1080 | 5 | 117.41 us | 0 | 17660.74 | 587.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | R8 | GREY | Native | Native | 1920x1080 | 5 | 64.31 us | 0 | 32242.31 | 321.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | R8 | Native | Native | 1920x1080 | 5 | 58.78 us | 0 | 35279.71 | 293.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | GREY | Native | Native | 1920x1080 | 5 | 67.19 us | 0 | 30860.36 | 335.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | R8 | Native | Native | 1920x1080 | 5 | 66.68 us | 0 | 31096.38 | 333.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | GREY | Native | Native | 1920x1080 | 5 | 59.37 us | 0 | 34924.97 | 296.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 108.01 us | 0 | 19197.69 | 540.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 103.14 us | 0 | 20104.52 | 515.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 1.99 ms | 0 | 1043.13 | 9.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 1.96 ms | 0 | 1060.49 | 9.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 2.03 ms | 0 | 1019.07 | 10.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 1.96 ms | 0 | 1057.44 | 9.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 1.96 ms | 0 | 1060.56 | 9.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 1.97 ms | 0 | 1054.77 | 9.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 2.11 ms | 1 | 982.96 | 10.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 1.98 ms | 0 | 1049.22 | 9.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 1.98 ms | 0 | 1044.92 | 9.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 2.08 ms | 1 | 997.82 | 10.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 2.10 ms | 1 | 985.66 | 10.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 5 | 2.01 ms | 0 | 1032.29 | 10.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | R8 | Native | n/a | 1920x1080 | 5 | 8.69 ms | 4 | 238.70 | 43.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | GREY | Native | n/a | 1920x1080 | 5 | 8.55 ms | 4 | 242.42 | 42.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | R8 | Native | n/a | 1920x1080 | 5 | 8.54 ms | 4 | 242.80 | 42.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | GREY | Native | n/a | 1920x1080 | 5 | 8.55 ms | 4 | 242.40 | 42.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 8.55 ms | 4 | 242.55 | 42.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | GREY | Native | n/a | 1920x1080 | 5 | 8.67 ms | 4 | 239.12 | 43.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 8.66 ms | 4 | 239.43 | 43.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 8.69 ms | 4 | 238.75 | 43.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.01 ms | 8 | 115.11 | 90.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 18.04 ms | 8 | 114.94 | 90.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.02 ms | 8 | 115.08 | 90.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 18.11 ms | 8 | 114.48 | 90.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 17.66 ms | 8 | 117.39 | 88.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 17.69 ms | 8 | 117.22 | 88.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 17.82 ms | 8 | 116.33 | 89.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 17.77 ms | 8 | 116.70 | 88.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.13 ms | 8 | 114.36 | 90.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 18.69 ms | 9 | 110.94 | 93.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 17.67 ms | 8 | 117.32 | 88.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 17.73 ms | 8 | 116.95 | 88.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 5 | 81.71 ms | 39 | 25.38 | 408.54 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 5 | 82.03 ms | 39 | 25.28 | 410.14 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 5 | 81.39 ms | 39 | 25.48 | 406.95 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 5 | 82.43 ms | 39 | 25.16 | 412.15 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 81.89 ms | 39 | 25.32 | 409.46 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 5 | 81.55 ms | 39 | 25.43 | 407.76 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 81.77 ms | 39 | 25.36 | 408.86 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 82.31 ms | 39 | 25.19 | 411.57 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 142.11 ms | 68 | 14.59 | 710.54 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 142.85 ms | 68 | 14.52 | 714.24 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 144.28 ms | 69 | 14.37 | 721.40 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 142.93 ms | 68 | 14.51 | 714.64 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 138.69 ms | 66 | 14.95 | 693.44 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 138.90 ms | 66 | 14.93 | 694.50 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 139.34 ms | 67 | 14.88 | 696.69 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 138.60 ms | 66 | 14.96 | 692.98 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 142.89 ms | 68 | 14.51 | 714.43 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 142.34 ms | 68 | 14.57 | 711.68 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 138.50 ms | 66 | 14.97 | 692.49 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 139.33 ms | 67 | 14.88 | 696.64 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 5 | 96.35 ms | 46 | 21.52 | 481.73 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 5 | 95.05 ms | 45 | 21.82 | 475.23 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 5 | 95.42 ms | 46 | 21.73 | 477.08 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 5 | 95.30 ms | 45 | 21.76 | 476.50 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 95.38 ms | 45 | 21.74 | 476.92 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 5 | 96.45 ms | 46 | 21.50 | 482.24 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 96.64 ms | 46 | 21.46 | 483.22 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 95.93 ms | 46 | 21.62 | 479.67 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 156.98 ms | 75 | 13.21 | 784.88 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 156.94 ms | 75 | 13.21 | 784.71 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 157.49 ms | 75 | 13.17 | 787.44 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 157.33 ms | 75 | 13.18 | 786.64 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 153.55 ms | 74 | 13.50 | 767.76 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 152.47 ms | 73 | 13.60 | 762.37 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 152.71 ms | 73 | 13.58 | 763.53 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 155.81 ms | 75 | 13.31 | 779.03 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 158.25 ms | 76 | 13.10 | 791.26 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 157.58 ms | 75 | 13.16 | 787.89 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 154.79 ms | 74 | 13.40 | 773.95 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 154.92 ms | 74 | 13.39 | 774.59 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | R8 | Native | n/a | 1920x1080 | 5 | 27.75 ms | 13 | 74.72 | 138.76 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | GREY | Native | n/a | 1920x1080 | 5 | 23.66 ms | 11 | 87.64 | 118.31 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | R8 | Native | n/a | 1920x1080 | 5 | 23.98 ms | 11 | 86.47 | 119.90 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | GREY | Native | n/a | 1920x1080 | 5 | 25.81 ms | 12 | 80.35 | 129.04 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 24.37 ms | 11 | 85.10 | 121.83 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | GREY | Native | n/a | 1920x1080 | 5 | 26.49 ms | 12 | 78.28 | 132.45 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 25.96 ms | 12 | 79.89 | 129.79 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 25.48 ms | 12 | 81.37 | 127.41 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 33.19 ms | 16 | 62.49 | 165.93 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 32.87 ms | 15 | 63.08 | 164.36 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 35.31 ms | 17 | 58.73 | 176.54 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 33.27 ms | 16 | 62.32 | 166.37 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 32.84 ms | 15 | 63.14 | 164.19 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 32.49 ms | 15 | 63.83 | 162.44 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 32.29 ms | 15 | 64.21 | 161.46 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 32.25 ms | 15 | 64.30 | 161.23 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 33.07 ms | 15 | 62.71 | 165.34 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 33.49 ms | 16 | 61.92 | 167.44 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 35.88 ms | 17 | 57.79 | 179.40 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 32.93 ms | 15 | 62.96 | 164.67 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | R8 | Native | n/a | 1920x1080 | 5 | 8.81 ms | 4 | 235.31 | 44.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | GREY | Native | n/a | 1920x1080 | 5 | 8.71 ms | 4 | 238.03 | 43.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | R8 | Native | n/a | 1920x1080 | 5 | 9.02 ms | 4 | 229.85 | 45.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | GREY | Native | n/a | 1920x1080 | 5 | 8.73 ms | 4 | 237.55 | 43.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 9.01 ms | 4 | 230.10 | 45.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | GREY | Native | n/a | 1920x1080 | 5 | 8.82 ms | 4 | 235.23 | 44.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 8.86 ms | 4 | 233.98 | 44.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 8.90 ms | 4 | 232.93 | 44.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.41 ms | 8 | 112.63 | 92.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 18.34 ms | 8 | 113.04 | 91.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.31 ms | 8 | 113.22 | 91.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 18.10 ms | 8 | 114.56 | 90.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 17.67 ms | 8 | 117.33 | 88.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 17.65 ms | 8 | 117.49 | 88.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 18.08 ms | 8 | 114.68 | 90.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 18.06 ms | 8 | 114.85 | 90.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 19.55 ms | 9 | 106.08 | 97.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 18.37 ms | 8 | 112.89 | 91.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 17.82 ms | 8 | 116.35 | 89.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 18.26 ms | 8 | 113.56 | 91.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 5 | 113.67 ms | 54 | 18.24 | 568.35 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 5 | 115.26 ms | 55 | 17.99 | 576.28 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 5 | 115.13 ms | 55 | 18.01 | 575.66 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 5 | 113.54 ms | 54 | 18.26 | 567.68 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 113.47 ms | 54 | 18.27 | 567.35 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 5 | 113.10 ms | 54 | 18.33 | 565.52 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 113.86 ms | 54 | 18.21 | 569.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 112.78 ms | 54 | 18.39 | 563.89 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 121.33 ms | 58 | 17.09 | 606.63 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 121.08 ms | 58 | 17.13 | 605.42 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 122.18 ms | 58 | 16.97 | 610.90 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 121.35 ms | 58 | 17.09 | 606.76 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 121.59 ms | 58 | 17.05 | 607.93 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 121.62 ms | 58 | 17.05 | 608.10 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 120.38 ms | 58 | 17.23 | 601.89 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 121.44 ms | 58 | 17.07 | 607.22 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 121.39 ms | 58 | 17.08 | 606.96 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 121.91 ms | 58 | 17.01 | 609.54 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 120.24 ms | 57 | 17.25 | 601.21 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 121.02 ms | 58 | 17.13 | 605.08 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 5 | 109.57 ms | 52 | 18.93 | 547.84 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 5 | 109.94 ms | 53 | 18.86 | 549.72 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 5 | 111.01 ms | 53 | 18.68 | 555.07 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 5 | 110.17 ms | 53 | 18.82 | 550.83 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 109.70 ms | 52 | 18.90 | 548.51 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 5 | 110.73 ms | 53 | 18.73 | 553.64 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 108.93 ms | 52 | 19.04 | 544.63 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 110.30 ms | 53 | 18.80 | 551.49 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 116.49 ms | 56 | 17.80 | 582.45 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 116.88 ms | 56 | 17.74 | 584.42 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 117.46 ms | 56 | 17.65 | 587.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 117.18 ms | 56 | 17.70 | 585.90 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 116.47 ms | 56 | 17.80 | 582.36 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 117.21 ms | 56 | 17.69 | 586.04 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 116.03 ms | 55 | 17.87 | 580.14 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 116.27 ms | 56 | 17.84 | 581.33 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 118.75 ms | 57 | 17.46 | 593.74 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 116.55 ms | 56 | 17.79 | 582.74 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 115.90 ms | 55 | 17.89 | 579.48 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 116.00 ms | 55 | 17.88 | 580.00 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | R8 | R8 | Native | n/a | 1920x1080 | 5 | 30.87 us | 0 | 67172.01 | 154.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | GREY | GREY | Native | n/a | 1920x1080 | 5 | 29.97 us | 0 | 69193.81 | 149.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | R8 | Native | n/a | 1920x1080 | 5 | 1.74 ms | 0 | 1188.76 | 8.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | GREY | Native | n/a | 1920x1080 | 5 | 1.51 ms | 0 | 1371.04 | 7.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | R8 | Native | n/a | 1920x1080 | 5 | 2.38 ms | 1 | 871.48 | 11.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | GREY | Native | n/a | 1920x1080 | 5 | 1.51 ms | 0 | 1369.55 | 7.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 1.51 ms | 0 | 1376.45 | 7.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | GREY | Native | n/a | 1920x1080 | 5 | 1.51 ms | 0 | 1370.19 | 7.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 1.81 ms | 0 | 1146.95 | 9.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.08 ms | 1 | 998.48 | 10.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 4.62 ms | 2 | 449.30 | 23.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 4.57 ms | 2 | 454.10 | 22.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 4.77 ms | 2 | 434.98 | 23.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 4.57 ms | 2 | 453.93 | 22.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 4.59 ms | 2 | 451.46 | 22.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 4.58 ms | 2 | 452.67 | 22.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 4.68 ms | 2 | 443.52 | 23.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 4.72 ms | 2 | 438.92 | 23.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 4.57 ms | 2 | 454.06 | 22.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 4.58 ms | 2 | 452.93 | 22.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 4.58 ms | 2 | 453.10 | 22.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 4.66 ms | 2 | 445.18 | 23.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | R8 | R8 | Native | n/a | 1920x1080 | 5 | 2.36 ms | 1 | 877.69 | 11.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | GREY | GREY | Native | n/a | 1920x1080 | 5 | 2.31 ms | 1 | 899.39 | 11.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | 3x3 rectangular binary morphology open | R8 | R8 | Native | n/a | 1920x1080 | 5 | 5.13 ms | 2 | 404.36 | 25.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | 3x3 rectangular binary morphology open | GREY | GREY | Native | n/a | 1920x1080 | 5 | 5.13 ms | 2 | 404.49 | 25.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | centered 3x3 ternary hit-or-miss transform | R8 | R8 | Native | n/a | 1920x1080 | 5 | 4.56 ms | 2 | 455.19 | 22.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | centered 3x3 ternary hit-or-miss transform | GREY | GREY | Native | n/a | 1920x1080 | 5 | 4.75 ms | 2 | 436.41 | 23.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative geodesic morphological reconstruction | R8 | R8 | Native | n/a | 1920x1080 | 5 | 2.48 ms | 1 | 834.93 | 12.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative geodesic morphological reconstruction | GREY | GREY | Native | n/a | 1920x1080 | 5 | 2.52 ms | 1 | 824.30 | 12.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | run-length connected component labeling | R8 | R8 | Native | n/a | 1920x1080 | 5 | 1.93 ms | 0 | 1073.49 | 9.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | run-length connected component labeling | GREY | GREY | Native | n/a | 1920x1080 | 5 | 2.13 ms | 1 | 974.43 | 10.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 5 | 3.17 ms | 1 | 654.13 | 15.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 5 | 3.17 ms | 1 | 654.72 | 15.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | R8 | R8 | Native | n/a | 1920x1080 | 5 | 1.28 ms | 0 | 1621.11 | 6.40 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | GREY | GREY | Native | n/a | 1920x1080 | 5 | 1.70 ms | 0 | 1223.17 | 8.48 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | run-length 4-connected border component removal | R8 | R8 | Native | n/a | 1920x1080 | 5 | 537.14 us | 0 | 3860.45 | 2.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | run-length 4-connected border component removal | GREY | GREY | Native | n/a | 1920x1080 | 5 | 516.14 us | 0 | 4017.54 | 2.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 5 | 5.31 ms | 2 | 390.85 | 26.53 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 5 | 5.45 ms | 2 | 380.44 | 27.25 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | R8 | Native | n/a | 1920x1080 | 5 | 2.43 ms | 1 | 851.80 | 12.17 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | GREY | Native | n/a | 1920x1080 | 5 | 2.40 ms | 1 | 865.35 | 11.98 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | R8 | Native | n/a | 1920x1080 | 5 | 2.58 ms | 1 | 805.10 | 12.88 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | GREY | Native | n/a | 1920x1080 | 5 | 2.51 ms | 1 | 825.15 | 12.57 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 2.56 ms | 1 | 808.45 | 12.82 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | GREY | Native | n/a | 1920x1080 | 5 | 2.46 ms | 1 | 844.01 | 12.28 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 2.22 ms | 1 | 932.14 | 11.12 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.17 ms | 1 | 957.42 | 10.83 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 2.16 ms | 1 | 961.01 | 10.79 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.08 ms | 1 | 995.88 | 10.41 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 2.12 ms | 1 | 977.55 | 10.61 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.07 ms | 0 | 1001.57 | 10.35 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 2.14 ms | 1 | 968.74 | 10.70 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.07 ms | 0 | 1000.73 | 10.36 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 2.09 ms | 1 | 990.61 | 10.47 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.06 ms | 0 | 1004.88 | 10.32 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 2.05 ms | 0 | 1013.00 | 10.23 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.02 ms | 0 | 1027.11 | 10.09 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 2.04 ms | 0 | 1017.98 | 10.18 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.03 ms | 0 | 1021.06 | 10.15 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | two-pass city-block L1 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 5 | 5.85 ms | 2 | 354.61 | 29.24 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | two-pass city-block L1 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 5 | 5.87 ms | 2 | 353.36 | 29.34 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | run-length component max-area foreground cleanup | R8 | R8 | Native | n/a | 1920x1080 | 5 | 4.18 ms | 2 | 495.59 | 20.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | run-length component max-area foreground cleanup | GREY | GREY | Native | n/a | 1920x1080 | 5 | 4.23 ms | 2 | 489.95 | 21.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | R8 | R8 | Native | n/a | 1920x1080 | 5 | 4.85 ms | 2 | 427.80 | 24.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | GREY | GREY | Native | n/a | 1920x1080 | 5 | 4.95 ms | 2 | 418.98 | 24.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher exact L2 EDT watershed seed preparation | R8 | R8 | Native | n/a | 1920x1080 | 5 | 39.58 ms | 19 | 52.39 | 197.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher exact L2 EDT watershed seed preparation | GREY | GREY | Native | n/a | 1920x1080 | 5 | 40.50 ms | 19 | 51.20 | 202.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image 3x3 majority filter | R8 | R8 | Native | n/a | 1920x1080 | 5 | 6.47 ms | 3 | 320.31 | 32.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image 3x3 majority filter | GREY | GREY | Native | n/a | 1920x1080 | 5 | 6.53 ms | 3 | 317.39 | 32.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | R8 | R8 | Native | n/a | 1920x1080 | 5 | 6.63 ms | 3 | 312.80 | 33.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | GREY | GREY | Native | n/a | 1920x1080 | 5 | 6.60 ms | 3 | 314.20 | 33.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 1025.72 ms | 494 | 2.02 | 5128.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 1023.01 ms | 493 | 2.03 | 5115.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 778.71 ms | 375 | 2.66 | 3893.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 775.51 ms | 373 | 2.67 | 3877.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | 3x3 rectangular morphological-gradient mask gate | R8 | R8 | Native | n/a | 1920x1080 | 5 | 4.55 ms | 2 | 455.66 | 22.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | 3x3 rectangular morphological-gradient mask gate | GREY | GREY | Native | n/a | 1920x1080 | 5 | 4.73 ms | 2 | 438.29 | 23.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | R8 | R8 | Native | n/a | 1920x1080 | 5 | 56.18 us | 0 | 36908.62 | 280.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | GREY | GREY | Native | n/a | 1920x1080 | 5 | 53.18 us | 0 | 38990.64 | 265.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | R8 | R8 | Native | n/a | 1920x1080 | 5 | 32.19 us | 0 | 64409.52 | 160.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | GREY | GREY | Native | n/a | 1920x1080 | 5 | 29.23 us | 0 | 70950.52 | 146.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | R8 | R8 | Native | n/a | 1920x1080 | 5 | 1.89 ms | 0 | 1099.13 | 9.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | GREY | GREY | Native | n/a | 1920x1080 | 5 | 1.95 ms | 0 | 1064.28 | 9.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
