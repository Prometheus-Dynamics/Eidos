# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold | fixed >= scalar threshold over luma source | R8 | R8 | Native | Native | 1920x1080 | 20 | 60.29 us | 0 | 34394.33 | 1.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | R8 | GREY | Native | Native | 1920x1080 | 20 | 45.34 us | 0 | 45736.47 | 906.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | R8 | Native | Native | 1920x1080 | 20 | 48.69 us | 0 | 42591.30 | 973.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | GREY | Native | Native | 1920x1080 | 20 | 54.38 us | 0 | 38132.37 | 1.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | R8 | Native | Native | 1920x1080 | 20 | 47.76 us | 0 | 43414.36 | 955.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | GREY | Native | Native | 1920x1080 | 20 | 54.42 us | 0 | 38100.84 | 1.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 84.00 us | 0 | 24686.01 | 1.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 83.06 us | 0 | 24964.48 | 1.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.53 ms | 0 | 1358.52 | 30.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.52 ms | 0 | 1364.36 | 30.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.52 ms | 0 | 1363.25 | 30.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.52 ms | 0 | 1361.42 | 30.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.56 ms | 0 | 1329.48 | 31.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.52 ms | 0 | 1360.56 | 30.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.52 ms | 0 | 1359.80 | 30.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.52 ms | 0 | 1360.57 | 30.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.54 ms | 0 | 1348.06 | 30.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.53 ms | 0 | 1358.32 | 30.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.52 ms | 0 | 1360.09 | 30.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.53 ms | 0 | 1359.57 | 30.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.89 ms | 1 | 533.73 | 77.70 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 3.89 ms | 1 | 533.64 | 77.72 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 3.85 ms | 1 | 537.90 | 77.10 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 3.85 ms | 1 | 538.77 | 76.98 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 3.91 ms | 1 | 529.77 | 78.28 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 3.98 ms | 1 | 520.86 | 79.62 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.38 ms | 2 | 385.65 | 107.54 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.41 ms | 2 | 383.40 | 108.17 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.31 ms | 2 | 390.48 | 106.21 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.20 ms | 2 | 398.94 | 103.96 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.24 ms | 2 | 395.53 | 104.85 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.21 ms | 2 | 397.79 | 104.26 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.24 ms | 2 | 396.05 | 104.71 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.23 ms | 2 | 396.52 | 104.59 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.26 ms | 2 | 393.86 | 105.30 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.24 ms | 2 | 395.82 | 104.77 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.23 ms | 2 | 396.67 | 104.55 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.24 ms | 2 | 395.49 | 104.86 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.22 ms | 2 | 397.46 | 104.34 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.20 ms | 2 | 399.03 | 103.93 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 6.27 ms | 3 | 330.84 | 125.35 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 6.38 ms | 3 | 325.01 | 127.60 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 6.24 ms | 3 | 332.29 | 124.81 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 6.28 ms | 3 | 330.33 | 125.55 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 6.24 ms | 3 | 332.55 | 124.71 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 6.41 ms | 3 | 323.44 | 128.22 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 4.32 ms | 2 | 479.72 | 86.45 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 4.41 ms | 2 | 470.38 | 88.17 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.65 ms | 2 | 367.15 | 112.96 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.70 ms | 2 | 364.08 | 113.91 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.62 ms | 2 | 368.73 | 112.47 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.71 ms | 2 | 363.08 | 114.22 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.64 ms | 2 | 367.62 | 112.81 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.68 ms | 2 | 365.32 | 113.52 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.66 ms | 2 | 366.23 | 113.24 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.74 ms | 2 | 361.35 | 114.77 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.65 ms | 2 | 367.19 | 112.94 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.63 ms | 2 | 368.46 | 112.55 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.66 ms | 2 | 366.33 | 113.21 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 5.75 ms | 2 | 360.93 | 114.90 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 20 | 352.84 us | 0 | 5876.83 | 7.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 20 | 347.13 us | 0 | 5973.47 | 6.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
