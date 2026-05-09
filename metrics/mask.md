# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold | fixed scalar threshold over luma source | R8 | R8 | Native | Native | 640x480 | 1 | 1.52 ms | 4 | 201.53 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | R8 | GREY | Native | Native | 640x480 | 1 | 1.45 ms | 4 | 211.59 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | GREY | R8 | Native | Native | 640x480 | 1 | 1.68 ms | 5 | 183.27 | 1.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | GREY | GREY | Native | Native | 640x480 | 1 | 1.44 ms | 4 | 213.11 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | NV12 | R8 | Native | Native | 640x480 | 1 | 1.67 ms | 5 | 184.44 | 1.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | NV12 | GREY | Native | Native | 640x480 | 1 | 1.45 ms | 4 | 211.91 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | YUYV | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 1.45 ms | 4 | 211.90 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | YUYV | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 1.53 ms | 4 | 200.59 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RG24 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.83 ms | 9 | 108.52 | 2.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RG24 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.59 ms | 8 | 118.47 | 2.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGB3 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.56 ms | 8 | 120.15 | 2.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGB3 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.54 ms | 8 | 120.76 | 2.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGR3 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.50 ms | 8 | 122.69 | 2.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGR3 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.53 ms | 8 | 121.64 | 2.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BG24 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.44 ms | 7 | 126.08 | 2.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BG24 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.44 ms | 7 | 125.94 | 2.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGBA | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.51 ms | 8 | 122.62 | 2.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGBA | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.54 ms | 8 | 120.79 | 2.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGRA | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.49 ms | 8 | 123.19 | 2.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGRA | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 2.52 ms | 8 | 122.15 | 2.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | R8 | R8 | Native | n/a | 640x480 | 1 | 2.79 ms | 9 | 109.93 | 2.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | R8 | GREY | Native | n/a | 640x480 | 1 | 2.77 ms | 9 | 110.85 | 2.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | GREY | R8 | Native | n/a | 640x480 | 1 | 2.76 ms | 8 | 111.12 | 2.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | GREY | GREY | Native | n/a | 640x480 | 1 | 2.82 ms | 9 | 108.83 | 2.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | NV12 | R8 | Native | n/a | 640x480 | 1 | 2.88 ms | 9 | 106.85 | 2.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | NV12 | GREY | Native | n/a | 640x480 | 1 | 3.21 ms | 10 | 95.84 | 3.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 2.86 ms | 9 | 107.29 | 2.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | YUYV | GREY | DerivedLuma | n/a | 640x480 | 1 | 2.94 ms | 9 | 104.44 | 2.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.14 ms | 16 | 59.81 | 5.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 5.00 ms | 16 | 61.48 | 5.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 4.96 ms | 16 | 61.91 | 4.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGB3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 5.01 ms | 16 | 61.30 | 5.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 4.85 ms | 15 | 63.29 | 4.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGR3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.82 ms | 15 | 63.76 | 4.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 4.85 ms | 15 | 63.39 | 4.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.85 ms | 15 | 63.38 | 4.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.00 ms | 16 | 61.50 | 5.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGBA | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.96 ms | 16 | 61.91 | 4.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 4.84 ms | 15 | 63.49 | 4.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGRA | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.78 ms | 15 | 64.28 | 4.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | R8 | R8 | Native | n/a | 640x480 | 1 | 12.58 ms | 40 | 24.41 | 12.58 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | R8 | GREY | Native | n/a | 640x480 | 1 | 12.60 ms | 41 | 24.39 | 12.60 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | GREY | R8 | Native | n/a | 640x480 | 1 | 12.53 ms | 40 | 24.51 | 12.53 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | GREY | GREY | Native | n/a | 640x480 | 1 | 12.57 ms | 40 | 24.44 | 12.57 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | NV12 | R8 | Native | n/a | 640x480 | 1 | 12.65 ms | 41 | 24.29 | 12.65 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | NV12 | GREY | Native | n/a | 640x480 | 1 | 12.69 ms | 41 | 24.20 | 12.69 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 12.69 ms | 41 | 24.20 | 12.69 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 640x480 | 1 | 12.68 ms | 41 | 24.23 | 12.68 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 22.23 ms | 72 | 13.82 | 22.23 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 21.69 ms | 70 | 14.16 | 21.69 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 23.48 ms | 76 | 13.08 | 23.48 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 22.86 ms | 74 | 13.44 | 22.86 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 23.29 ms | 75 | 13.19 | 23.29 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 20.76 ms | 67 | 14.80 | 20.76 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 20.89 ms | 68 | 14.70 | 20.89 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 21.79 ms | 70 | 14.10 | 21.79 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 21.66 ms | 70 | 14.18 | 21.66 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 640x480 | 1 | 22.01 ms | 71 | 13.96 | 22.01 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 20.81 ms | 67 | 14.76 | 20.81 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 640x480 | 1 | 22.04 ms | 71 | 13.94 | 22.04 ms | 2.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | R8 | R8 | Native | n/a | 640x480 | 1 | 14.86 ms | 48 | 20.67 | 14.86 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | R8 | GREY | Native | n/a | 640x480 | 1 | 14.91 ms | 48 | 20.60 | 14.91 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | GREY | R8 | Native | n/a | 640x480 | 1 | 14.80 ms | 48 | 20.76 | 14.80 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | GREY | GREY | Native | n/a | 640x480 | 1 | 14.86 ms | 48 | 20.67 | 14.86 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | NV12 | R8 | Native | n/a | 640x480 | 1 | 15.00 ms | 48 | 20.48 | 15.00 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | NV12 | GREY | Native | n/a | 640x480 | 1 | 14.74 ms | 47 | 20.84 | 14.74 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 14.58 ms | 47 | 21.07 | 14.58 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 640x480 | 1 | 14.67 ms | 47 | 20.94 | 14.67 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 23.77 ms | 77 | 12.93 | 23.77 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 24.41 ms | 79 | 12.59 | 24.41 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 23.92 ms | 77 | 12.84 | 23.92 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 23.48 ms | 76 | 13.08 | 23.48 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 24.13 ms | 78 | 12.73 | 24.13 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 24.68 ms | 80 | 12.45 | 24.68 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 23.79 ms | 77 | 12.91 | 23.79 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 23.58 ms | 76 | 13.03 | 23.58 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 23.44 ms | 76 | 13.10 | 23.44 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 640x480 | 1 | 25.68 ms | 83 | 11.96 | 25.68 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 23.14 ms | 75 | 13.27 | 23.14 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 640x480 | 1 | 23.35 ms | 76 | 13.16 | 23.35 ms | 5.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | R8 | R8 | Native | n/a | 640x480 | 1 | 4.44 ms | 14 | 69.26 | 4.44 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | R8 | GREY | Native | n/a | 640x480 | 1 | 3.51 ms | 11 | 87.58 | 3.51 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | GREY | R8 | Native | n/a | 640x480 | 1 | 3.95 ms | 12 | 77.76 | 3.95 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | GREY | GREY | Native | n/a | 640x480 | 1 | 3.94 ms | 12 | 77.94 | 3.94 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | NV12 | R8 | Native | n/a | 640x480 | 1 | 3.96 ms | 12 | 77.64 | 3.96 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | NV12 | GREY | Native | n/a | 640x480 | 1 | 3.80 ms | 12 | 80.89 | 3.80 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 4.47 ms | 14 | 68.77 | 4.47 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | YUYV | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.53 ms | 14 | 67.74 | 4.53 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.78 ms | 18 | 53.19 | 5.78 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 5.48 ms | 17 | 56.09 | 5.48 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.49 ms | 17 | 55.95 | 5.49 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGB3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 5.59 ms | 18 | 54.96 | 5.59 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.41 ms | 17 | 56.78 | 5.41 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGR3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.73 ms | 15 | 64.91 | 4.73 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 4.82 ms | 15 | 63.68 | 4.82 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.88 ms | 15 | 62.92 | 4.88 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.32 ms | 17 | 57.72 | 5.32 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGBA | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.78 ms | 15 | 64.28 | 4.78 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 4.83 ms | 15 | 63.57 | 4.83 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGRA | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.85 ms | 15 | 63.28 | 4.85 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | R8 | R8 | Native | n/a | 640x480 | 1 | 2.76 ms | 8 | 111.49 | 2.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | R8 | GREY | Native | n/a | 640x480 | 1 | 2.70 ms | 8 | 113.92 | 2.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | GREY | R8 | Native | n/a | 640x480 | 1 | 2.74 ms | 8 | 112.16 | 2.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | GREY | GREY | Native | n/a | 640x480 | 1 | 2.73 ms | 8 | 112.61 | 2.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | NV12 | R8 | Native | n/a | 640x480 | 1 | 2.91 ms | 9 | 105.45 | 2.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | NV12 | GREY | Native | n/a | 640x480 | 1 | 2.93 ms | 9 | 104.77 | 2.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 3.09 ms | 10 | 99.36 | 3.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | YUYV | GREY | DerivedLuma | n/a | 640x480 | 1 | 3.08 ms | 10 | 99.87 | 3.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.07 ms | 16 | 60.63 | 5.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.95 ms | 16 | 62.01 | 4.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 4.98 ms | 16 | 61.70 | 4.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGB3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 5.00 ms | 16 | 61.47 | 5.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.00 ms | 16 | 61.49 | 5.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGR3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.99 ms | 16 | 61.62 | 4.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.07 ms | 16 | 60.56 | 5.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.78 ms | 15 | 64.30 | 4.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.09 ms | 16 | 60.31 | 5.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGBA | GREY | DerivedLuma | n/a | 640x480 | 1 | 5.17 ms | 16 | 59.38 | 5.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 4.94 ms | 16 | 62.23 | 4.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGRA | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.95 ms | 16 | 62.10 | 4.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | R8 | R8 | Native | n/a | 640x480 | 1 | 18.70 ms | 60 | 16.43 | 18.70 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | R8 | GREY | Native | n/a | 640x480 | 1 | 18.63 ms | 60 | 16.49 | 18.63 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | GREY | R8 | Native | n/a | 640x480 | 1 | 18.52 ms | 60 | 16.59 | 18.52 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | GREY | GREY | Native | n/a | 640x480 | 1 | 18.58 ms | 60 | 16.53 | 18.58 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | NV12 | R8 | Native | n/a | 640x480 | 1 | 18.53 ms | 60 | 16.57 | 18.53 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | NV12 | GREY | Native | n/a | 640x480 | 1 | 18.41 ms | 59 | 16.69 | 18.41 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 18.42 ms | 59 | 16.67 | 18.42 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | YUYV | GREY | DerivedLuma | n/a | 640x480 | 1 | 18.37 ms | 59 | 16.72 | 18.37 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 19.47 ms | 63 | 15.78 | 19.47 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 19.33 ms | 62 | 15.89 | 19.33 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 19.07 ms | 62 | 16.11 | 19.07 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 19.37 ms | 63 | 15.86 | 19.37 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 19.36 ms | 63 | 15.87 | 19.36 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 20.20 ms | 65 | 15.21 | 20.20 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 19.62 ms | 63 | 15.66 | 19.62 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 19.13 ms | 62 | 16.06 | 19.13 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 19.08 ms | 62 | 16.10 | 19.08 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGBA | GREY | DerivedLuma | n/a | 640x480 | 1 | 19.09 ms | 62 | 16.09 | 19.09 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 19.18 ms | 62 | 16.01 | 19.18 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGRA | GREY | DerivedLuma | n/a | 640x480 | 1 | 19.45 ms | 63 | 15.80 | 19.45 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | R8 | R8 | Native | n/a | 640x480 | 1 | 17.37 ms | 56 | 17.69 | 17.37 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | R8 | GREY | Native | n/a | 640x480 | 1 | 17.31 ms | 56 | 17.75 | 17.31 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | GREY | R8 | Native | n/a | 640x480 | 1 | 17.72 ms | 57 | 17.34 | 17.72 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | GREY | GREY | Native | n/a | 640x480 | 1 | 17.44 ms | 56 | 17.61 | 17.44 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | NV12 | R8 | Native | n/a | 640x480 | 1 | 17.65 ms | 57 | 17.40 | 17.65 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | NV12 | GREY | Native | n/a | 640x480 | 1 | 18.29 ms | 59 | 16.80 | 18.29 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 17.47 ms | 56 | 17.59 | 17.47 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | YUYV | GREY | DerivedLuma | n/a | 640x480 | 1 | 17.59 ms | 57 | 17.46 | 17.59 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 18.84 ms | 61 | 16.30 | 18.84 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 18.14 ms | 59 | 16.94 | 18.14 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 18.24 ms | 59 | 16.84 | 18.24 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 18.90 ms | 61 | 16.25 | 18.90 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 18.47 ms | 60 | 16.63 | 18.47 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 18.49 ms | 60 | 16.62 | 18.49 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 18.67 ms | 60 | 16.45 | 18.67 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 18.64 ms | 60 | 16.48 | 18.64 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 18.68 ms | 60 | 16.44 | 18.68 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGBA | GREY | DerivedLuma | n/a | 640x480 | 1 | 18.69 ms | 60 | 16.44 | 18.69 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 19.31 ms | 62 | 15.91 | 19.31 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGRA | GREY | DerivedLuma | n/a | 640x480 | 1 | 18.34 ms | 59 | 16.75 | 18.34 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | R8 | R8 | Native | n/a | 640x480 | 1 | 5.76 us | 0 | 53333.33 | 5.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | GREY | GREY | Native | n/a | 640x480 | 1 | 6.95 us | 0 | 44201.44 | 6.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | R8 | Native | n/a | 640x480 | 1 | 2.90 ms | 9 | 105.92 | 2.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | GREY | Native | n/a | 640x480 | 1 | 2.93 ms | 9 | 104.73 | 2.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | R8 | Native | n/a | 640x480 | 1 | 2.94 ms | 9 | 104.50 | 2.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | GREY | Native | n/a | 640x480 | 1 | 2.87 ms | 9 | 106.88 | 2.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | R8 | Native | n/a | 640x480 | 1 | 2.87 ms | 9 | 106.87 | 2.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | GREY | Native | n/a | 640x480 | 1 | 2.89 ms | 9 | 106.13 | 2.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 3.02 ms | 9 | 101.85 | 3.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | GREY | DerivedLuma | n/a | 640x480 | 1 | 3.11 ms | 10 | 98.77 | 3.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.22 ms | 16 | 58.84 | 5.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 5.25 ms | 17 | 58.56 | 5.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.31 ms | 17 | 57.86 | 5.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 5.24 ms | 17 | 58.61 | 5.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.03 ms | 16 | 61.10 | 5.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 5.04 ms | 16 | 60.97 | 5.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.06 ms | 16 | 60.71 | 5.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 5.06 ms | 16 | 60.74 | 5.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.25 ms | 17 | 58.46 | 5.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | GREY | DerivedLuma | n/a | 640x480 | 1 | 5.37 ms | 17 | 57.22 | 5.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 5.01 ms | 16 | 61.26 | 5.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | GREY | DerivedLuma | n/a | 640x480 | 1 | 4.96 ms | 16 | 61.91 | 4.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | R8 | R8 | Native | n/a | 640x480 | 1 | 347.35 us | 1 | 884.42 | 347.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | GREY | GREY | Native | n/a | 640x480 | 1 | 347.24 us | 1 | 884.70 | 347.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | rect-kernel binary morphology | R8 | R8 | Native | n/a | 640x480 | 1 | 5.61 ms | 18 | 54.74 | 5.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | rect-kernel binary morphology | GREY | GREY | Native | n/a | 640x480 | 1 | 4.83 ms | 15 | 63.58 | 4.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | ternary-kernel hit-or-miss | R8 | R8 | Native | n/a | 640x480 | 1 | 4.96 ms | 16 | 61.97 | 4.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | ternary-kernel hit-or-miss | GREY | GREY | Native | n/a | 640x480 | 1 | 5.13 ms | 16 | 59.89 | 5.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative morphological reconstruction | R8 | R8 | Native | n/a | 640x480 | 1 | 382.15 us | 1 | 803.88 | 382.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative morphological reconstruction | GREY | GREY | Native | n/a | 640x480 | 1 | 360.57 us | 1 | 851.97 | 360.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | flood-fill connected component labeling | R8 | R8 | Native | n/a | 640x480 | 1 | 4.61 ms | 15 | 66.66 | 4.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | flood-fill connected component labeling | GREY | GREY | Native | n/a | 640x480 | 1 | 4.69 ms | 15 | 65.53 | 4.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block downscale | R8 | R8 | Native | n/a | 640x480 | 1 | 474.08 us | 1 | 648.00 | 474.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block downscale | GREY | GREY | Native | n/a | 640x480 | 1 | 459.49 us | 1 | 668.57 | 459.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | R8 | R8 | Native | n/a | 640x480 | 1 | 176.83 us | 0 | 1737.24 | 176.83 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | GREY | GREY | Native | n/a | 640x480 | 1 | 175.31 us | 0 | 1752.29 | 175.31 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | border-connected component removal | R8 | R8 | Native | n/a | 640x480 | 1 | 6.24 ms | 20 | 49.26 | 6.24 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | border-connected component removal | GREY | GREY | Native | n/a | 640x480 | 1 | 5.44 ms | 17 | 56.42 | 5.44 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded binary flood fill | R8 | R8 | Native | n/a | 640x480 | 1 | 2.07 ms | 6 | 148.18 | 2.07 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded binary flood fill | GREY | GREY | Native | n/a | 640x480 | 1 | 2.04 ms | 6 | 150.37 | 2.04 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | R8 | R8 | Native | n/a | 640x480 | 1 | 534.56 us | 1 | 574.68 | 534.56 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | R8 | GREY | Native | n/a | 640x480 | 1 | 597.92 us | 1 | 513.78 | 597.92 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | GREY | R8 | Native | n/a | 640x480 | 1 | 557.71 us | 1 | 550.83 | 557.71 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | GREY | GREY | Native | n/a | 640x480 | 1 | 532.52 us | 1 | 576.88 | 532.52 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | NV12 | R8 | Native | n/a | 640x480 | 1 | 584.83 us | 1 | 525.28 | 584.83 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | NV12 | GREY | Native | n/a | 640x480 | 1 | 561.01 us | 1 | 547.59 | 561.01 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 468.82 us | 1 | 655.27 | 468.82 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | YUYV | GREY | DerivedLuma | n/a | 640x480 | 1 | 456.16 us | 1 | 673.45 | 456.16 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 740.17 us | 2 | 415.04 | 740.17 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 454.17 us | 1 | 676.40 | 454.17 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 497.48 us | 1 | 617.51 | 497.48 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGB3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 480.60 us | 1 | 639.20 | 480.60 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 494.58 us | 1 | 621.14 | 494.58 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGR3 | GREY | DerivedLuma | n/a | 640x480 | 1 | 458.41 us | 1 | 670.15 | 458.41 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 484.15 us | 1 | 634.52 | 484.15 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BG24 | GREY | DerivedLuma | n/a | 640x480 | 1 | 451.66 us | 1 | 680.16 | 451.66 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 373.81 us | 1 | 821.82 | 373.81 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGBA | GREY | DerivedLuma | n/a | 640x480 | 1 | 410.63 us | 1 | 748.13 | 410.63 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 437.16 us | 1 | 702.72 | 437.16 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGRA | GREY | DerivedLuma | n/a | 640x480 | 1 | 419.41 us | 1 | 732.46 | 419.41 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | mask distance transform | R8 | R8 | Native | n/a | 640x480 | 1 | 1.18 ms | 3 | 261.38 | 1.18 ms | 1.17 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | mask distance transform | GREY | GREY | Native | n/a | 640x480 | 1 | 930.55 us | 3 | 330.13 | 930.55 us | 1.17 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | component area cleanup | R8 | R8 | Native | n/a | 640x480 | 1 | 4.79 ms | 15 | 64.20 | 4.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | component area cleanup | GREY | GREY | Native | n/a | 640x480 | 1 | 4.59 ms | 14 | 66.93 | 4.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background component area cleanup | R8 | R8 | Native | n/a | 640x480 | 1 | 1.00 ms | 3 | 306.90 | 1.00 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background component area cleanup | GREY | GREY | Native | n/a | 640x480 | 1 | 866.12 us | 2 | 354.68 | 866.12 us | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | distance-transform watershed seed preparation | R8 | R8 | Native | n/a | 640x480 | 1 | 829.10 ms | 2698 | 0.37 | 829.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | distance-transform watershed seed preparation | GREY | GREY | Native | n/a | 640x480 | 1 | 793.06 ms | 2581 | 0.39 | 793.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image neighborhood majority filter | R8 | R8 | Native | n/a | 640x480 | 1 | 1.06 ms | 3 | 290.02 | 1.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image neighborhood majority filter | GREY | GREY | Native | n/a | 640x480 | 1 | 1.07 ms | 3 | 288.03 | 1.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image sparse-neighborhood pruning | R8 | R8 | Native | n/a | 640x480 | 1 | 1.07 ms | 3 | 288.02 | 1.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image sparse-neighborhood pruning | GREY | GREY | Native | n/a | 640x480 | 1 | 1.52 ms | 4 | 201.45 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative morphology skeletonization | R8 | R8 | Native | n/a | 640x480 | 1 | 1107.80 ms | 3606 | 0.28 | 1107.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative morphology skeletonization | GREY | GREY | Native | n/a | 640x480 | 1 | 1003.69 ms | 3267 | 0.31 | 1003.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | morphological gradient mask gate | R8 | R8 | Native | n/a | 640x480 | 1 | 8.35 ms | 27 | 36.80 | 8.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | morphological gradient mask gate | GREY | GREY | Native | n/a | 640x480 | 1 | 7.52 ms | 24 | 40.87 | 7.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | R8 | R8 | Native | n/a | 640x480 | 1 | 11.89 us | 0 | 25836.84 | 11.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | GREY | GREY | Native | n/a | 640x480 | 1 | 17.75 us | 0 | 17306.07 | 17.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | R8 | R8 | Native | n/a | 640x480 | 1 | 8.86 us | 0 | 34672.69 | 8.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | GREY | GREY | Native | n/a | 640x480 | 1 | 10.82 us | 0 | 28389.24 | 10.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | R8 | R8 | Native | n/a | 640x480 | 1 | 344.31 us | 1 | 892.23 | 344.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | GREY | GREY | Native | n/a | 640x480 | 1 | 390.77 us | 1 | 786.15 | 390.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | R8 | R8 | Native | Native | 1280x720 | 1 | 4.39 ms | 4 | 210.12 | 4.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | R8 | GREY | Native | Native | 1280x720 | 1 | 4.42 ms | 4 | 208.63 | 4.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | GREY | R8 | Native | Native | 1280x720 | 1 | 4.53 ms | 4 | 203.25 | 4.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | GREY | GREY | Native | Native | 1280x720 | 1 | 4.54 ms | 4 | 203.08 | 4.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | NV12 | R8 | Native | Native | 1280x720 | 1 | 4.48 ms | 4 | 205.53 | 4.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | NV12 | GREY | Native | Native | 1280x720 | 1 | 4.89 ms | 5 | 188.43 | 4.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | YUYV | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 4.74 ms | 5 | 194.28 | 4.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | YUYV | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 6.26 ms | 6 | 147.32 | 6.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RG24 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 8.64 ms | 9 | 106.61 | 8.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RG24 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 7.74 ms | 8 | 118.99 | 7.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGB3 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 7.77 ms | 8 | 118.66 | 7.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGB3 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 8.29 ms | 8 | 111.18 | 8.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGR3 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 7.48 ms | 8 | 123.23 | 7.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGR3 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 7.54 ms | 8 | 122.24 | 7.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BG24 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 7.60 ms | 8 | 121.23 | 7.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BG24 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 7.80 ms | 8 | 118.12 | 7.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGBA | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 9.74 ms | 10 | 94.60 | 9.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGBA | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 8.17 ms | 8 | 112.75 | 8.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGRA | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 7.45 ms | 8 | 123.66 | 7.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGRA | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 7.43 ms | 8 | 123.96 | 7.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | R8 | R8 | Native | n/a | 1280x720 | 1 | 9.09 ms | 9 | 101.44 | 9.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | R8 | GREY | Native | n/a | 1280x720 | 1 | 9.72 ms | 10 | 94.81 | 9.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | GREY | R8 | Native | n/a | 1280x720 | 1 | 10.12 ms | 10 | 91.05 | 10.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | GREY | GREY | Native | n/a | 1280x720 | 1 | 9.28 ms | 10 | 99.31 | 9.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | NV12 | R8 | Native | n/a | 1280x720 | 1 | 9.10 ms | 9 | 101.26 | 9.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | NV12 | GREY | Native | n/a | 1280x720 | 1 | 9.10 ms | 9 | 101.31 | 9.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 10.30 ms | 11 | 89.49 | 10.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | YUYV | GREY | DerivedLuma | n/a | 1280x720 | 1 | 9.28 ms | 10 | 99.34 | 9.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.66 ms | 18 | 55.33 | 16.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 16.62 ms | 18 | 55.45 | 16.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.60 ms | 18 | 55.52 | 16.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGB3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 17.09 ms | 18 | 53.93 | 17.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 17.02 ms | 18 | 54.14 | 17.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGR3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 18.67 ms | 20 | 49.36 | 18.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.76 ms | 18 | 54.99 | 16.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 18.54 ms | 20 | 49.72 | 18.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 18.66 ms | 20 | 49.38 | 18.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGBA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 16.41 ms | 17 | 56.17 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.37 ms | 17 | 56.29 | 16.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGRA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 16.73 ms | 18 | 55.10 | 16.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | R8 | R8 | Native | n/a | 1280x720 | 1 | 50.79 ms | 55 | 18.15 | 50.79 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | R8 | GREY | Native | n/a | 1280x720 | 1 | 47.67 ms | 51 | 19.33 | 47.67 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | GREY | R8 | Native | n/a | 1280x720 | 1 | 42.65 ms | 46 | 21.61 | 42.65 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | GREY | GREY | Native | n/a | 1280x720 | 1 | 45.55 ms | 49 | 20.23 | 45.55 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | NV12 | R8 | Native | n/a | 1280x720 | 1 | 53.67 ms | 58 | 17.17 | 53.67 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | NV12 | GREY | Native | n/a | 1280x720 | 1 | 54.80 ms | 59 | 16.82 | 54.80 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 41.39 ms | 44 | 22.27 | 41.39 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1280x720 | 1 | 44.58 ms | 48 | 20.67 | 44.58 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 64.86 ms | 70 | 14.21 | 64.86 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 64.86 ms | 70 | 14.21 | 64.86 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 67.16 ms | 72 | 13.72 | 67.16 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 64.86 ms | 70 | 14.21 | 64.86 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 64.16 ms | 69 | 14.36 | 64.16 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 64.45 ms | 69 | 14.30 | 64.45 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 70.97 ms | 77 | 12.99 | 70.97 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 74.39 ms | 80 | 12.39 | 74.39 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 70.59 ms | 76 | 13.06 | 70.59 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 70.63 ms | 76 | 13.05 | 70.63 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 64.27 ms | 69 | 14.34 | 64.27 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 69.79 ms | 75 | 13.21 | 69.79 ms | 5.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | R8 | R8 | Native | n/a | 1280x720 | 1 | 48.42 ms | 52 | 19.03 | 48.42 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | R8 | GREY | Native | n/a | 1280x720 | 1 | 45.52 ms | 49 | 20.25 | 45.52 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | GREY | R8 | Native | n/a | 1280x720 | 1 | 47.31 ms | 51 | 19.48 | 47.31 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | GREY | GREY | Native | n/a | 1280x720 | 1 | 50.77 ms | 55 | 18.15 | 50.77 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | NV12 | R8 | Native | n/a | 1280x720 | 1 | 45.96 ms | 49 | 20.05 | 45.96 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | NV12 | GREY | Native | n/a | 1280x720 | 1 | 47.20 ms | 51 | 19.53 | 47.20 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 45.91 ms | 49 | 20.07 | 45.91 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1280x720 | 1 | 48.77 ms | 52 | 18.90 | 48.77 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 77.92 ms | 84 | 11.83 | 77.92 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 82.82 ms | 89 | 11.13 | 82.82 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 76.97 ms | 83 | 11.97 | 76.97 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 74.44 ms | 80 | 12.38 | 74.44 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 71.44 ms | 77 | 12.90 | 71.44 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 72.82 ms | 79 | 12.66 | 72.82 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 70.04 ms | 76 | 13.16 | 70.04 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 72.23 ms | 78 | 12.76 | 72.23 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 89.02 ms | 96 | 10.35 | 89.02 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 82.79 ms | 89 | 11.13 | 82.79 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 81.49 ms | 88 | 11.31 | 81.49 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 88.93 ms | 96 | 10.36 | 88.93 ms | 10.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | R8 | R8 | Native | n/a | 1280x720 | 1 | 16.38 ms | 17 | 56.26 | 16.38 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | R8 | GREY | Native | n/a | 1280x720 | 1 | 14.85 ms | 16 | 62.06 | 14.85 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | GREY | R8 | Native | n/a | 1280x720 | 1 | 14.64 ms | 15 | 62.94 | 14.64 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | GREY | GREY | Native | n/a | 1280x720 | 1 | 14.41 ms | 15 | 63.95 | 14.41 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | NV12 | R8 | Native | n/a | 1280x720 | 1 | 20.17 ms | 21 | 45.70 | 20.17 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | NV12 | GREY | Native | n/a | 1280x720 | 1 | 21.70 ms | 23 | 42.46 | 21.70 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 17.66 ms | 19 | 52.19 | 17.66 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | YUYV | GREY | DerivedLuma | n/a | 1280x720 | 1 | 22.14 ms | 24 | 41.62 | 22.14 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 20.16 ms | 21 | 45.72 | 20.16 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 19.21 ms | 20 | 47.98 | 19.21 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 19.25 ms | 20 | 47.87 | 19.25 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGB3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 20.83 ms | 22 | 44.24 | 20.83 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 21.52 ms | 23 | 42.82 | 21.52 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGR3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 18.37 ms | 19 | 50.16 | 18.37 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 21.66 ms | 23 | 42.56 | 21.66 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 18.01 ms | 19 | 51.16 | 18.01 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 22.55 ms | 24 | 40.86 | 22.55 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGBA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 20.26 ms | 21 | 45.48 | 20.26 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.97 ms | 18 | 54.31 | 16.97 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGRA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 19.07 ms | 20 | 48.34 | 19.07 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | R8 | R8 | Native | n/a | 1280x720 | 1 | 9.29 ms | 10 | 99.18 | 9.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | R8 | GREY | Native | n/a | 1280x720 | 1 | 8.39 ms | 9 | 109.81 | 8.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | GREY | R8 | Native | n/a | 1280x720 | 1 | 9.27 ms | 10 | 99.42 | 9.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | GREY | GREY | Native | n/a | 1280x720 | 1 | 9.51 ms | 10 | 96.92 | 9.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | NV12 | R8 | Native | n/a | 1280x720 | 1 | 9.73 ms | 10 | 94.72 | 9.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | NV12 | GREY | Native | n/a | 1280x720 | 1 | 10.97 ms | 11 | 83.97 | 10.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 8.91 ms | 9 | 103.47 | 8.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | YUYV | GREY | DerivedLuma | n/a | 1280x720 | 1 | 8.53 ms | 9 | 107.99 | 8.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.63 ms | 18 | 55.43 | 16.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 16.78 ms | 18 | 54.93 | 16.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.75 ms | 17 | 58.51 | 15.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGB3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 15.06 ms | 16 | 61.20 | 15.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 14.59 ms | 15 | 63.16 | 14.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGR3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 15.47 ms | 16 | 59.58 | 15.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.39 ms | 16 | 59.90 | 15.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 15.00 ms | 16 | 61.42 | 15.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.08 ms | 16 | 61.11 | 15.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGBA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 15.73 ms | 17 | 58.57 | 15.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 14.50 ms | 15 | 63.54 | 14.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGRA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 14.56 ms | 15 | 63.30 | 14.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | R8 | R8 | Native | n/a | 1280x720 | 1 | 56.16 ms | 60 | 16.41 | 56.16 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | R8 | GREY | Native | n/a | 1280x720 | 1 | 56.79 ms | 61 | 16.23 | 56.79 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | GREY | R8 | Native | n/a | 1280x720 | 1 | 55.51 ms | 60 | 16.60 | 55.51 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | GREY | GREY | Native | n/a | 1280x720 | 1 | 55.73 ms | 60 | 16.54 | 55.73 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | NV12 | R8 | Native | n/a | 1280x720 | 1 | 55.76 ms | 60 | 16.53 | 55.76 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | NV12 | GREY | Native | n/a | 1280x720 | 1 | 57.01 ms | 61 | 16.16 | 57.01 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 56.48 ms | 61 | 16.32 | 56.48 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1280x720 | 1 | 56.45 ms | 61 | 16.33 | 56.45 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 59.27 ms | 64 | 15.55 | 59.27 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 59.21 ms | 64 | 15.57 | 59.21 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 61.16 ms | 66 | 15.07 | 61.16 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 61.40 ms | 66 | 15.01 | 61.40 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 59.19 ms | 64 | 15.57 | 59.19 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 63.97 ms | 69 | 14.41 | 63.97 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 64.49 ms | 69 | 14.29 | 64.49 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 60.16 ms | 65 | 15.32 | 60.16 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 61.81 ms | 67 | 14.91 | 61.81 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 59.55 ms | 64 | 15.48 | 59.55 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 58.64 ms | 63 | 15.72 | 58.64 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 58.69 ms | 63 | 15.70 | 58.69 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | R8 | R8 | Native | n/a | 1280x720 | 1 | 54.44 ms | 59 | 16.93 | 54.44 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | R8 | GREY | Native | n/a | 1280x720 | 1 | 59.33 ms | 64 | 15.53 | 59.33 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | GREY | R8 | Native | n/a | 1280x720 | 1 | 55.45 ms | 60 | 16.62 | 55.45 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | GREY | GREY | Native | n/a | 1280x720 | 1 | 54.89 ms | 59 | 16.79 | 54.89 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | NV12 | R8 | Native | n/a | 1280x720 | 1 | 54.69 ms | 59 | 16.85 | 54.69 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | NV12 | GREY | Native | n/a | 1280x720 | 1 | 54.41 ms | 59 | 16.94 | 54.41 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 53.85 ms | 58 | 17.11 | 53.85 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1280x720 | 1 | 54.04 ms | 58 | 17.05 | 54.04 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 56.97 ms | 61 | 16.18 | 56.97 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 58.65 ms | 63 | 15.71 | 58.65 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 56.95 ms | 61 | 16.18 | 56.95 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 60.26 ms | 65 | 15.29 | 60.26 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 57.29 ms | 62 | 16.09 | 57.29 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 58.73 ms | 63 | 15.69 | 58.73 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 57.41 ms | 62 | 16.05 | 57.41 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 57.12 ms | 61 | 16.13 | 57.12 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 56.82 ms | 61 | 16.22 | 56.82 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 57.22 ms | 62 | 16.11 | 57.22 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 70.26 ms | 76 | 13.12 | 70.26 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 58.07 ms | 63 | 15.87 | 58.07 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | R8 | R8 | Native | n/a | 1280x720 | 1 | 69.98 us | 0 | 13169.29 | 69.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | GREY | GREY | Native | n/a | 1280x720 | 1 | 50.01 us | 0 | 18427.95 | 50.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | R8 | Native | n/a | 1280x720 | 1 | 15.23 ms | 16 | 60.49 | 15.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | GREY | Native | n/a | 1280x720 | 1 | 15.11 ms | 16 | 60.98 | 15.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | R8 | Native | n/a | 1280x720 | 1 | 9.37 ms | 10 | 98.35 | 9.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | GREY | Native | n/a | 1280x720 | 1 | 9.35 ms | 10 | 98.55 | 9.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | R8 | Native | n/a | 1280x720 | 1 | 9.76 ms | 10 | 94.42 | 9.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | GREY | Native | n/a | 1280x720 | 1 | 9.75 ms | 10 | 94.55 | 9.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 9.11 ms | 9 | 101.17 | 9.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | GREY | DerivedLuma | n/a | 1280x720 | 1 | 9.96 ms | 10 | 92.53 | 9.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.07 ms | 17 | 57.36 | 16.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 16.20 ms | 17 | 56.88 | 16.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.57 ms | 17 | 55.62 | 16.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 16.16 ms | 17 | 57.04 | 16.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.45 ms | 16 | 59.67 | 15.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 15.87 ms | 17 | 58.08 | 15.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.20 ms | 17 | 56.90 | 16.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 15.96 ms | 17 | 57.73 | 15.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 15.81 ms | 17 | 58.28 | 15.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 16.69 ms | 18 | 55.22 | 16.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 16.43 ms | 17 | 56.09 | 16.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 17.82 ms | 19 | 51.71 | 17.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | R8 | R8 | Native | n/a | 1280x720 | 1 | 1.12 ms | 1 | 820.62 | 1.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | GREY | GREY | Native | n/a | 1280x720 | 1 | 1.10 ms | 1 | 841.17 | 1.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | rect-kernel binary morphology | R8 | R8 | Native | n/a | 1280x720 | 1 | 16.20 ms | 17 | 56.91 | 16.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | rect-kernel binary morphology | GREY | GREY | Native | n/a | 1280x720 | 1 | 15.90 ms | 17 | 57.97 | 15.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | ternary-kernel hit-or-miss | R8 | R8 | Native | n/a | 1280x720 | 1 | 15.25 ms | 16 | 60.44 | 15.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | ternary-kernel hit-or-miss | GREY | GREY | Native | n/a | 1280x720 | 1 | 15.19 ms | 16 | 60.67 | 15.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative morphological reconstruction | R8 | R8 | Native | n/a | 1280x720 | 1 | 1.27 ms | 1 | 725.32 | 1.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative morphological reconstruction | GREY | GREY | Native | n/a | 1280x720 | 1 | 1.18 ms | 1 | 783.81 | 1.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | flood-fill connected component labeling | R8 | R8 | Native | n/a | 1280x720 | 1 | 13.31 ms | 14 | 69.23 | 13.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | flood-fill connected component labeling | GREY | GREY | Native | n/a | 1280x720 | 1 | 13.23 ms | 14 | 69.66 | 13.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block downscale | R8 | R8 | Native | n/a | 1280x720 | 1 | 1.42 ms | 1 | 650.38 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block downscale | GREY | GREY | Native | n/a | 1280x720 | 1 | 1.40 ms | 1 | 657.24 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | R8 | R8 | Native | n/a | 1280x720 | 1 | 488.22 us | 0 | 1887.68 | 488.22 us | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | GREY | GREY | Native | n/a | 1280x720 | 1 | 466.73 us | 0 | 1974.60 | 466.73 us | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | border-connected component removal | R8 | R8 | Native | n/a | 1280x720 | 1 | 16.26 ms | 17 | 56.68 | 16.26 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | border-connected component removal | GREY | GREY | Native | n/a | 1280x720 | 1 | 18.27 ms | 19 | 50.45 | 18.27 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded binary flood fill | R8 | R8 | Native | n/a | 1280x720 | 1 | 4.69 ms | 5 | 196.55 | 4.69 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded binary flood fill | GREY | GREY | Native | n/a | 1280x720 | 1 | 3.62 ms | 3 | 254.65 | 3.62 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | R8 | R8 | Native | n/a | 1280x720 | 1 | 1.27 ms | 1 | 728.03 | 1.27 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | R8 | GREY | Native | n/a | 1280x720 | 1 | 1.26 ms | 1 | 732.08 | 1.26 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | GREY | R8 | Native | n/a | 1280x720 | 1 | 1.28 ms | 1 | 718.86 | 1.28 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | GREY | GREY | Native | n/a | 1280x720 | 1 | 1.25 ms | 1 | 735.93 | 1.25 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | NV12 | R8 | Native | n/a | 1280x720 | 1 | 1.46 ms | 1 | 632.06 | 1.46 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | NV12 | GREY | Native | n/a | 1280x720 | 1 | 1.26 ms | 1 | 729.23 | 1.26 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 1.02 ms | 1 | 904.93 | 1.02 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | YUYV | GREY | DerivedLuma | n/a | 1280x720 | 1 | 1.10 ms | 1 | 837.70 | 1.10 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 1.50 ms | 1 | 612.88 | 1.50 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 1.10 ms | 1 | 838.35 | 1.10 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 1.08 ms | 1 | 850.95 | 1.08 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGB3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 1.07 ms | 1 | 861.63 | 1.07 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 1.09 ms | 1 | 845.65 | 1.09 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGR3 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 1.06 ms | 1 | 869.88 | 1.06 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 1.10 ms | 1 | 835.91 | 1.10 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BG24 | GREY | DerivedLuma | n/a | 1280x720 | 1 | 1.24 ms | 1 | 745.72 | 1.24 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 1.40 ms | 1 | 658.32 | 1.40 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGBA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 1.12 ms | 1 | 821.95 | 1.12 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 1.09 ms | 1 | 847.83 | 1.09 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGRA | GREY | DerivedLuma | n/a | 1280x720 | 1 | 1.02 ms | 1 | 903.78 | 1.02 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | mask distance transform | R8 | R8 | Native | n/a | 1280x720 | 1 | 3.21 ms | 3 | 286.86 | 3.21 ms | 3.52 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | mask distance transform | GREY | GREY | Native | n/a | 1280x720 | 1 | 3.14 ms | 3 | 293.14 | 3.14 ms | 3.52 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | component area cleanup | R8 | R8 | Native | n/a | 1280x720 | 1 | 16.73 ms | 18 | 55.08 | 16.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | component area cleanup | GREY | GREY | Native | n/a | 1280x720 | 1 | 15.27 ms | 16 | 60.35 | 15.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background component area cleanup | R8 | R8 | Native | n/a | 1280x720 | 1 | 2.94 ms | 3 | 313.25 | 2.94 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background component area cleanup | GREY | GREY | Native | n/a | 1280x720 | 1 | 2.63 ms | 2 | 350.59 | 2.63 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | distance-transform watershed seed preparation | R8 | R8 | Native | n/a | 1280x720 | 1 | 5942.81 ms | 6448 | 0.16 | 5942.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | distance-transform watershed seed preparation | GREY | GREY | Native | n/a | 1280x720 | 1 | 5959.60 ms | 6466 | 0.15 | 5959.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image neighborhood majority filter | R8 | R8 | Native | n/a | 1280x720 | 1 | 3.15 ms | 3 | 292.55 | 3.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image neighborhood majority filter | GREY | GREY | Native | n/a | 1280x720 | 1 | 3.42 ms | 3 | 269.56 | 3.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image sparse-neighborhood pruning | R8 | R8 | Native | n/a | 1280x720 | 1 | 3.30 ms | 3 | 278.87 | 3.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image sparse-neighborhood pruning | GREY | GREY | Native | n/a | 1280x720 | 1 | 3.34 ms | 3 | 275.90 | 3.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative morphology skeletonization | R8 | R8 | Native | n/a | 1280x720 | 1 | 3055.43 ms | 3315 | 0.30 | 3055.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative morphology skeletonization | GREY | GREY | Native | n/a | 1280x720 | 1 | 2964.06 ms | 3216 | 0.31 | 2964.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | morphological gradient mask gate | R8 | R8 | Native | n/a | 1280x720 | 1 | 23.31 ms | 25 | 39.54 | 23.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | morphological gradient mask gate | GREY | GREY | Native | n/a | 1280x720 | 1 | 22.72 ms | 24 | 40.56 | 22.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | R8 | R8 | Native | n/a | 1280x720 | 1 | 54.36 us | 0 | 16953.64 | 54.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | GREY | GREY | Native | n/a | 1280x720 | 1 | 48.39 us | 0 | 19044.86 | 48.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | R8 | R8 | Native | n/a | 1280x720 | 1 | 27.25 us | 0 | 33818.94 | 27.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | GREY | GREY | Native | n/a | 1280x720 | 1 | 14.97 us | 0 | 61559.01 | 14.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | R8 | R8 | Native | n/a | 1280x720 | 1 | 883.20 us | 0 | 1043.47 | 883.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | GREY | GREY | Native | n/a | 1280x720 | 1 | 879.42 us | 0 | 1047.96 | 879.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | R8 | R8 | Native | Native | 1920x1080 | 1 | 17.95 ms | 8 | 115.54 | 17.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | R8 | GREY | Native | Native | 1920x1080 | 1 | 17.87 ms | 8 | 116.04 | 17.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | GREY | R8 | Native | Native | 1920x1080 | 1 | 17.66 ms | 8 | 117.42 | 17.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | GREY | GREY | Native | Native | 1920x1080 | 1 | 17.88 ms | 8 | 115.97 | 17.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | NV12 | R8 | Native | Native | 1920x1080 | 1 | 17.71 ms | 8 | 117.10 | 17.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | NV12 | GREY | Native | Native | 1920x1080 | 1 | 9.82 ms | 4 | 211.08 | 9.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 9.71 ms | 4 | 213.59 | 9.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 9.74 ms | 4 | 212.86 | 9.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 17.27 ms | 8 | 120.09 | 17.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 17.09 ms | 8 | 121.31 | 17.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 17.76 ms | 8 | 116.77 | 17.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 17.31 ms | 8 | 119.80 | 17.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 17.21 ms | 8 | 120.46 | 17.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 16.35 ms | 7 | 126.83 | 16.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 16.44 ms | 7 | 126.12 | 16.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 16.72 ms | 8 | 124.04 | 16.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 17.16 ms | 8 | 120.86 | 17.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 16.94 ms | 8 | 122.44 | 16.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 16.58 ms | 7 | 125.10 | 16.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed scalar threshold over luma source | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 16.82 ms | 8 | 123.29 | 16.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | R8 | R8 | Native | n/a | 1920x1080 | 1 | 18.59 ms | 8 | 111.55 | 18.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | R8 | GREY | Native | n/a | 1920x1080 | 1 | 18.33 ms | 8 | 113.15 | 18.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | GREY | R8 | Native | n/a | 1920x1080 | 1 | 18.54 ms | 8 | 111.83 | 18.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | GREY | GREY | Native | n/a | 1920x1080 | 1 | 18.42 ms | 8 | 112.55 | 18.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 18.49 ms | 8 | 112.14 | 18.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | NV12 | GREY | Native | n/a | 1920x1080 | 1 | 18.49 ms | 8 | 112.17 | 18.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 18.79 ms | 9 | 110.35 | 18.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 18.63 ms | 8 | 111.29 | 18.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 33.10 ms | 15 | 62.65 | 33.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 33.46 ms | 16 | 61.98 | 33.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 32.90 ms | 15 | 63.04 | 32.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 33.26 ms | 16 | 62.35 | 33.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 32.28 ms | 15 | 64.24 | 32.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 32.00 ms | 15 | 64.81 | 32.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 32.83 ms | 15 | 63.17 | 32.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 32.61 ms | 15 | 63.60 | 32.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 34.92 ms | 16 | 59.39 | 34.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 32.63 ms | 15 | 63.55 | 32.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 32.47 ms | 15 | 63.86 | 32.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | histogram Otsu threshold over luma source | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 33.24 ms | 16 | 62.38 | 33.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 1 | 84.78 ms | 40 | 24.46 | 84.78 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 1 | 86.05 ms | 41 | 24.10 | 86.05 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 1 | 86.12 ms | 41 | 24.08 | 86.12 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 1 | 84.28 ms | 40 | 24.60 | 84.28 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 84.41 ms | 40 | 24.57 | 84.41 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 1 | 88.68 ms | 42 | 23.38 | 88.68 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 87.73 ms | 42 | 23.64 | 87.73 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 85.42 ms | 41 | 24.28 | 85.42 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 142.49 ms | 68 | 14.55 | 142.49 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 146.96 ms | 70 | 14.11 | 146.96 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 144.49 ms | 69 | 14.35 | 144.49 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 143.48 ms | 69 | 14.45 | 143.48 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 140.37 ms | 67 | 14.77 | 140.37 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 147.61 ms | 71 | 14.05 | 147.61 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 140.44 ms | 67 | 14.76 | 140.44 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 139.35 ms | 67 | 14.88 | 139.35 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 145.99 ms | 70 | 14.20 | 145.99 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 145.90 ms | 70 | 14.21 | 145.90 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 140.25 ms | 67 | 14.79 | 140.25 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | local mean adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 138.88 ms | 66 | 14.93 | 138.88 ms | 7.50 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 1 | 98.22 ms | 47 | 21.11 | 98.22 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 1 | 99.13 ms | 47 | 20.92 | 99.13 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 1 | 98.46 ms | 47 | 21.06 | 98.46 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 1 | 97.83 ms | 47 | 21.20 | 97.83 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 97.56 ms | 47 | 21.25 | 97.56 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 1 | 99.27 ms | 47 | 20.89 | 99.27 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 99.21 ms | 47 | 20.90 | 99.21 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 100.10 ms | 48 | 20.72 | 100.10 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 158.51 ms | 76 | 13.08 | 158.51 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 159.34 ms | 76 | 13.01 | 159.34 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 161.12 ms | 77 | 12.87 | 161.12 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 159.19 ms | 76 | 13.03 | 159.19 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 157.11 ms | 75 | 13.20 | 157.11 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 155.14 ms | 74 | 13.37 | 155.14 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 157.95 ms | 76 | 13.13 | 157.95 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 154.17 ms | 74 | 13.45 | 154.17 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 217.02 ms | 104 | 9.55 | 217.02 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 252.26 ms | 121 | 8.22 | 252.26 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 269.15 ms | 129 | 7.70 | 269.15 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | local Gaussian adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 155.90 ms | 75 | 13.30 | 155.90 ms | 15.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | R8 | R8 | Native | n/a | 1920x1080 | 1 | 29.81 ms | 14 | 69.55 | 29.81 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | R8 | GREY | Native | n/a | 1920x1080 | 1 | 26.80 ms | 12 | 77.36 | 26.80 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | GREY | R8 | Native | n/a | 1920x1080 | 1 | 29.83 ms | 14 | 69.52 | 29.83 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | GREY | GREY | Native | n/a | 1920x1080 | 1 | 29.55 ms | 14 | 70.17 | 29.55 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 28.94 ms | 13 | 71.65 | 28.94 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | NV12 | GREY | Native | n/a | 1920x1080 | 1 | 31.68 ms | 15 | 65.45 | 31.68 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 30.37 ms | 14 | 68.28 | 30.37 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 31.04 ms | 14 | 66.80 | 31.04 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 38.99 ms | 18 | 53.19 | 38.99 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 37.08 ms | 17 | 55.92 | 37.08 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 38.21 ms | 18 | 54.27 | 38.21 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 39.75 ms | 19 | 52.16 | 39.75 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 39.74 ms | 19 | 52.18 | 39.74 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 38.82 ms | 18 | 53.41 | 38.82 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 37.37 ms | 18 | 55.48 | 37.37 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 39.13 ms | 18 | 52.99 | 39.13 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 36.89 ms | 17 | 56.21 | 36.89 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 37.40 ms | 18 | 55.45 | 37.40 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 37.63 ms | 18 | 55.11 | 37.63 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level hysteresis threshold with connectivity | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 36.89 ms | 17 | 56.21 | 36.89 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | R8 | R8 | Native | n/a | 1920x1080 | 1 | 18.65 ms | 8 | 111.17 | 18.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | R8 | GREY | Native | n/a | 1920x1080 | 1 | 18.78 ms | 9 | 110.39 | 18.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | GREY | R8 | Native | n/a | 1920x1080 | 1 | 18.67 ms | 9 | 111.09 | 18.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | GREY | GREY | Native | n/a | 1920x1080 | 1 | 18.62 ms | 8 | 111.36 | 18.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 19.12 ms | 9 | 108.44 | 19.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | NV12 | GREY | Native | n/a | 1920x1080 | 1 | 19.69 ms | 9 | 105.29 | 19.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 19.97 ms | 9 | 103.82 | 19.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 18.41 ms | 8 | 112.61 | 18.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 33.47 ms | 16 | 61.96 | 33.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 33.72 ms | 16 | 61.50 | 33.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 39.46 ms | 19 | 52.55 | 39.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 33.80 ms | 16 | 61.35 | 33.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 32.78 ms | 15 | 63.25 | 32.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 32.73 ms | 15 | 63.35 | 32.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 32.22 ms | 15 | 64.35 | 32.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 32.06 ms | 15 | 64.68 | 32.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 33.07 ms | 15 | 62.69 | 33.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 33.75 ms | 16 | 61.44 | 33.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 32.21 ms | 15 | 64.37 | 32.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | histogram triangle threshold over luma source | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 32.32 ms | 15 | 64.15 | 32.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 1 | 123.55 ms | 59 | 16.78 | 123.55 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 1 | 122.59 ms | 59 | 16.91 | 122.59 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 1 | 120.87 ms | 58 | 17.16 | 120.87 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 1 | 120.29 ms | 58 | 17.24 | 120.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 121.78 ms | 58 | 17.03 | 121.78 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 1 | 162.86 ms | 78 | 12.73 | 162.86 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 122.95 ms | 59 | 16.86 | 122.95 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 122.88 ms | 59 | 16.88 | 122.88 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 133.16 ms | 64 | 15.57 | 133.16 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 131.18 ms | 63 | 15.81 | 131.18 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 128.67 ms | 62 | 16.12 | 128.67 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 130.22 ms | 62 | 15.92 | 130.22 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 129.68 ms | 62 | 15.99 | 129.68 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 132.67 ms | 63 | 15.63 | 132.67 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 128.80 ms | 62 | 16.10 | 128.80 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 131.72 ms | 63 | 15.74 | 131.72 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 132.89 ms | 64 | 15.60 | 132.89 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 130.37 ms | 62 | 15.91 | 130.37 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 129.87 ms | 62 | 15.97 | 129.87 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | local Sauvola statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 128.93 ms | 62 | 16.08 | 128.93 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 1 | 119.51 ms | 57 | 17.35 | 119.51 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 1 | 119.73 ms | 57 | 17.32 | 119.73 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 1 | 118.65 ms | 57 | 17.48 | 118.65 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 1 | 118.29 ms | 57 | 17.53 | 118.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 118.06 ms | 56 | 17.56 | 118.06 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 1 | 118.87 ms | 57 | 17.44 | 118.87 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 117.37 ms | 56 | 17.67 | 117.37 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 118.71 ms | 57 | 17.47 | 118.71 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 127.79 ms | 61 | 16.23 | 127.79 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 125.68 ms | 60 | 16.50 | 125.68 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 124.81 ms | 60 | 16.61 | 124.81 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 124.68 ms | 60 | 16.63 | 124.68 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 124.47 ms | 60 | 16.66 | 124.47 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 124.59 ms | 60 | 16.64 | 124.59 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 125.68 ms | 60 | 16.50 | 125.68 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 124.82 ms | 60 | 16.61 | 124.82 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 125.40 ms | 60 | 16.54 | 125.40 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 124.02 ms | 59 | 16.72 | 124.02 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 125.24 ms | 60 | 16.56 | 125.24 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | local Niblack statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 125.99 ms | 60 | 16.46 | 125.99 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | R8 | R8 | Native | n/a | 1920x1080 | 1 | 89.67 us | 0 | 23124.53 | 89.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | GREY | GREY | Native | n/a | 1920x1080 | 1 | 55.00 us | 0 | 37701.13 | 55.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | R8 | Native | n/a | 1920x1080 | 1 | 19.69 ms | 9 | 105.30 | 19.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | GREY | Native | n/a | 1920x1080 | 1 | 19.85 ms | 9 | 104.46 | 19.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | R8 | Native | n/a | 1920x1080 | 1 | 20.25 ms | 9 | 102.40 | 20.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | GREY | Native | n/a | 1920x1080 | 1 | 19.65 ms | 9 | 105.51 | 19.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 20.07 ms | 9 | 103.32 | 20.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | GREY | Native | n/a | 1920x1080 | 1 | 19.76 ms | 9 | 104.94 | 19.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 21.18 ms | 10 | 97.89 | 21.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 20.21 ms | 9 | 102.63 | 20.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 34.49 ms | 16 | 60.13 | 34.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 35.32 ms | 17 | 58.70 | 35.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 34.48 ms | 16 | 60.13 | 34.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 34.62 ms | 16 | 59.89 | 34.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 33.68 ms | 16 | 61.57 | 33.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 33.54 ms | 16 | 61.83 | 33.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 33.68 ms | 16 | 61.57 | 33.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 33.62 ms | 16 | 61.69 | 33.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 34.63 ms | 16 | 59.87 | 34.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 34.61 ms | 16 | 59.91 | 34.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 34.55 ms | 16 | 60.01 | 34.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 34.18 ms | 16 | 60.67 | 34.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | R8 | R8 | Native | n/a | 1920x1080 | 1 | 2.38 ms | 1 | 872.38 | 2.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | GREY | GREY | Native | n/a | 1920x1080 | 1 | 2.38 ms | 1 | 871.83 | 2.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | rect-kernel binary morphology | R8 | R8 | Native | n/a | 1920x1080 | 1 | 33.78 ms | 16 | 61.38 | 33.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | rect-kernel binary morphology | GREY | GREY | Native | n/a | 1920x1080 | 1 | 34.70 ms | 16 | 59.75 | 34.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | ternary-kernel hit-or-miss | R8 | R8 | Native | n/a | 1920x1080 | 1 | 33.76 ms | 16 | 61.42 | 33.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | ternary-kernel hit-or-miss | GREY | GREY | Native | n/a | 1920x1080 | 1 | 32.20 ms | 15 | 64.40 | 32.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative morphological reconstruction | R8 | R8 | Native | n/a | 1920x1080 | 1 | 2.45 ms | 1 | 845.67 | 2.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative morphological reconstruction | GREY | GREY | Native | n/a | 1920x1080 | 1 | 2.65 ms | 1 | 782.40 | 2.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | flood-fill connected component labeling | R8 | R8 | Native | n/a | 1920x1080 | 1 | 34.84 ms | 16 | 59.51 | 34.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | flood-fill connected component labeling | GREY | GREY | Native | n/a | 1920x1080 | 1 | 33.51 ms | 16 | 61.88 | 33.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block downscale | R8 | R8 | Native | n/a | 1920x1080 | 1 | 3.16 ms | 1 | 655.53 | 3.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block downscale | GREY | GREY | Native | n/a | 1920x1080 | 1 | 3.15 ms | 1 | 659.21 | 3.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | R8 | R8 | Native | n/a | 1920x1080 | 1 | 2.07 ms | 0 | 1002.39 | 2.07 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | GREY | GREY | Native | n/a | 1920x1080 | 1 | 1.44 ms | 0 | 1438.42 | 1.44 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | border-connected component removal | R8 | R8 | Native | n/a | 1920x1080 | 1 | 36.24 ms | 17 | 57.22 | 36.24 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | border-connected component removal | GREY | GREY | Native | n/a | 1920x1080 | 1 | 38.85 ms | 18 | 53.37 | 38.85 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 1 | 7.54 ms | 3 | 274.86 | 7.54 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 1 | 5.89 ms | 2 | 352.07 | 5.89 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | R8 | R8 | Native | n/a | 1920x1080 | 1 | 2.64 ms | 1 | 786.18 | 2.64 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | R8 | GREY | Native | n/a | 1920x1080 | 1 | 2.48 ms | 1 | 836.92 | 2.48 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | GREY | R8 | Native | n/a | 1920x1080 | 1 | 2.78 ms | 1 | 744.71 | 2.78 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | GREY | GREY | Native | n/a | 1920x1080 | 1 | 2.59 ms | 1 | 800.45 | 2.59 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 3.01 ms | 1 | 689.89 | 3.01 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | NV12 | GREY | Native | n/a | 1920x1080 | 1 | 2.70 ms | 1 | 767.22 | 2.70 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 2.41 ms | 1 | 859.47 | 2.41 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 2.48 ms | 1 | 834.54 | 2.48 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 3.17 ms | 1 | 654.23 | 3.17 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 2.48 ms | 1 | 834.82 | 2.48 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 2.36 ms | 1 | 878.28 | 2.36 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 2.38 ms | 1 | 869.54 | 2.38 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 2.31 ms | 1 | 897.19 | 2.31 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 2.36 ms | 1 | 879.37 | 2.36 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 2.71 ms | 1 | 764.49 | 2.71 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 2.29 ms | 1 | 906.18 | 2.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 2.85 ms | 1 | 728.34 | 2.85 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 2.25 ms | 1 | 921.50 | 2.25 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 2.22 ms | 1 | 931.99 | 2.22 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded luma tolerance flood fill | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 1 | 2.26 ms | 1 | 915.82 | 2.26 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | mask distance transform | R8 | R8 | Native | n/a | 1920x1080 | 1 | 6.40 ms | 3 | 323.97 | 6.40 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | mask distance transform | GREY | GREY | Native | n/a | 1920x1080 | 1 | 6.27 ms | 3 | 330.64 | 6.27 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | component area cleanup | R8 | R8 | Native | n/a | 1920x1080 | 1 | 36.84 ms | 17 | 56.29 | 36.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | component area cleanup | GREY | GREY | Native | n/a | 1920x1080 | 1 | 35.54 ms | 17 | 58.35 | 35.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background component area cleanup | R8 | R8 | Native | n/a | 1920x1080 | 1 | 6.29 ms | 3 | 329.52 | 6.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background component area cleanup | GREY | GREY | Native | n/a | 1920x1080 | 1 | 7.29 ms | 3 | 284.59 | 7.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | distance-transform watershed seed preparation | R8 | R8 | Native | n/a | 1920x1080 | 1 | 32068.38 ms | 15465 | 0.06 | 32068.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | distance-transform watershed seed preparation | GREY | GREY | Native | n/a | 1920x1080 | 1 | 31632.78 ms | 15255 | 0.07 | 31632.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image neighborhood majority filter | R8 | R8 | Native | n/a | 1920x1080 | 1 | 7.41 ms | 3 | 279.88 | 7.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image neighborhood majority filter | GREY | GREY | Native | n/a | 1920x1080 | 1 | 6.96 ms | 3 | 298.12 | 6.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image sparse-neighborhood pruning | R8 | R8 | Native | n/a | 1920x1080 | 1 | 7.47 ms | 3 | 277.42 | 7.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image sparse-neighborhood pruning | GREY | GREY | Native | n/a | 1920x1080 | 1 | 7.64 ms | 3 | 271.55 | 7.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 1 | 6511.19 ms | 3140 | 0.32 | 6511.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 1 | 6424.64 ms | 3098 | 0.32 | 6424.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | morphological gradient mask gate | R8 | R8 | Native | n/a | 1920x1080 | 1 | 48.73 ms | 23 | 42.55 | 48.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | morphological gradient mask gate | GREY | GREY | Native | n/a | 1920x1080 | 1 | 48.03 ms | 23 | 43.18 | 48.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | R8 | R8 | Native | n/a | 1920x1080 | 1 | 153.68 us | 0 | 13492.80 | 153.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | GREY | GREY | Native | n/a | 1920x1080 | 1 | 74.18 us | 0 | 27953.25 | 74.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | R8 | R8 | Native | n/a | 1920x1080 | 1 | 37.01 us | 0 | 56026.59 | 37.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | GREY | GREY | Native | n/a | 1920x1080 | 1 | 39.08 us | 0 | 53059.03 | 39.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | R8 | R8 | Native | n/a | 1920x1080 | 1 | 1.91 ms | 0 | 1085.79 | 1.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | GREY | GREY | Native | n/a | 1920x1080 | 1 | 1.95 ms | 0 | 1061.46 | 1.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
