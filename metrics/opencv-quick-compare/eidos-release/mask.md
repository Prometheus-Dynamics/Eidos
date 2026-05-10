# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold | fixed >= scalar threshold over luma source | R8 | R8 | Native | Native | 1920x1080 | 20 | 52.79 us | 0 | 39280.17 | 1.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | R8 | GREY | Native | Native | 1920x1080 | 20 | 51.98 us | 0 | 39891.50 | 1.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | R8 | Native | Native | 1920x1080 | 20 | 57.59 us | 0 | 36008.13 | 1.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | GREY | Native | Native | 1920x1080 | 20 | 52.81 us | 0 | 39268.26 | 1.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | R8 | Native | Native | 1920x1080 | 20 | 46.68 us | 0 | 44420.64 | 933.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | GREY | Native | Native | 1920x1080 | 20 | 48.67 us | 0 | 42602.67 | 973.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 79.69 us | 0 | 26019.20 | 1.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 82.81 us | 0 | 25039.85 | 1.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.25 ms | 1 | 923.37 | 44.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.25 ms | 1 | 920.88 | 45.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.35 ms | 1 | 881.43 | 47.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.30 ms | 1 | 902.73 | 45.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.25 ms | 1 | 920.01 | 45.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.26 ms | 1 | 916.22 | 45.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.31 ms | 1 | 895.73 | 46.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.27 ms | 1 | 914.13 | 45.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.35 ms | 1 | 880.53 | 47.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.25 ms | 1 | 921.11 | 45.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.26 ms | 1 | 916.95 | 45.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 2.31 ms | 1 | 899.44 | 46.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 6.54 ms | 3 | 317.27 | 130.72 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 6.38 ms | 3 | 325.12 | 127.56 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 6.31 ms | 3 | 328.68 | 126.18 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 6.30 ms | 3 | 329.18 | 125.98 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 6.32 ms | 3 | 328.34 | 126.31 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 6.30 ms | 3 | 329.00 | 126.06 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 7.65 ms | 3 | 270.93 | 153.07 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 7.75 ms | 3 | 267.61 | 154.97 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 13.54 ms | 6 | 153.14 | 270.81 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 13.60 ms | 6 | 152.42 | 272.08 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 13.57 ms | 6 | 152.78 | 271.45 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 13.37 ms | 6 | 155.14 | 267.32 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 13.37 ms | 6 | 155.07 | 267.44 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 13.38 ms | 6 | 154.93 | 267.69 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 13.40 ms | 6 | 154.77 | 267.95 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 13.34 ms | 6 | 155.39 | 266.89 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 13.38 ms | 6 | 155.03 | 267.50 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 13.52 ms | 6 | 153.36 | 270.43 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 13.58 ms | 6 | 152.69 | 271.62 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 13.42 ms | 6 | 154.51 | 268.41 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 6.85 ms | 3 | 302.66 | 137.03 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 6.85 ms | 3 | 302.71 | 137.00 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 6.83 ms | 3 | 303.73 | 136.54 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 6.84 ms | 3 | 302.95 | 136.89 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 7.02 ms | 3 | 295.43 | 140.38 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 7.02 ms | 3 | 295.51 | 140.34 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 9.72 ms | 4 | 213.32 | 194.41 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 9.69 ms | 4 | 214.06 | 193.74 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.15 ms | 4 | 204.21 | 203.08 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 10.16 ms | 4 | 204.05 | 203.24 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.11 ms | 4 | 205.02 | 202.28 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 10.31 ms | 4 | 201.17 | 206.16 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.17 ms | 4 | 203.85 | 203.44 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 10.12 ms | 4 | 204.93 | 202.37 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.06 ms | 4 | 206.02 | 201.30 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 10.23 ms | 4 | 202.63 | 204.67 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.30 ms | 4 | 201.32 | 206.00 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 10.17 ms | 4 | 203.84 | 203.45 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.13 ms | 4 | 204.78 | 202.52 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 9.98 ms | 4 | 207.72 | 199.65 ms | 20.68 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
