# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold | fixed >= scalar threshold over luma source | R8 | R8 | Native | Native | 32x32 | 1 | 7.05 us | 6 | 145.25 | 7.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | R8 | GREY | Native | Native | 32x32 | 1 | 1.22 us | 1 | 839.34 | 1.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | R8 | Native | Native | 32x32 | 1 | 960 ns | 0 | 1066.67 | 960 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | GREY | GREY | Native | Native | 32x32 | 1 | 890 ns | 0 | 1150.56 | 890 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | R8 | Native | Native | 32x32 | 1 | 1.16 us | 1 | 882.76 | 1.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | NV12 | GREY | Native | Native | 32x32 | 1 | 1.03 us | 1 | 994.17 | 1.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 1.30 us | 1 | 787.69 | 1.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | YUYV | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 1.19 us | 1 | 860.50 | 1.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.30 us | 2 | 445.22 | 2.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RG24 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.12 us | 2 | 483.02 | 2.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.09 us | 2 | 489.95 | 2.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGB3 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 1.98 us | 1 | 517.17 | 1.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.11 us | 2 | 485.31 | 2.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGR3 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.04 us | 1 | 501.71 | 2.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.09 us | 2 | 489.95 | 2.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BG24 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.03 us | 1 | 504.43 | 2.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.12 us | 2 | 483.02 | 2.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | RGBA | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.27 us | 2 | 451.10 | 2.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.15 us | 2 | 476.28 | 2.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold | fixed >= scalar threshold over luma source | BGRA | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 2.03 us | 1 | 504.43 | 2.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | R8 | Native | n/a | 32x32 | 1 | 6.45 us | 6 | 158.76 | 6.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | R8 | GREY | Native | n/a | 32x32 | 1 | 5.86 us | 5 | 174.74 | 5.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | R8 | Native | n/a | 32x32 | 1 | 5.72 us | 5 | 179.02 | 5.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | GREY | GREY | Native | n/a | 32x32 | 1 | 5.70 us | 5 | 179.65 | 5.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | R8 | Native | n/a | 32x32 | 1 | 5.70 us | 5 | 179.65 | 5.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | NV12 | GREY | Native | n/a | 32x32 | 1 | 5.70 us | 5 | 179.65 | 5.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 5.60 us | 5 | 182.86 | 5.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | YUYV | GREY | DerivedLuma | n/a | 32x32 | 1 | 5.49 us | 5 | 186.52 | 5.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 11.12 us | 10 | 92.09 | 11.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 11.06 us | 10 | 92.59 | 11.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.61 us | 10 | 96.51 | 10.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 10.43 us | 10 | 98.17 | 10.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.03 us | 9 | 102.09 | 10.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 9.79 us | 9 | 104.60 | 9.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.79 us | 9 | 104.60 | 9.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 13.32 us | 13 | 76.88 | 13.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.80 us | 10 | 94.81 | 10.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | RGBA | GREY | DerivedLuma | n/a | 32x32 | 1 | 10.56 us | 10 | 96.97 | 10.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.06 us | 9 | 101.79 | 10.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_otsu | Otsu between-class variance histogram threshold | BGRA | GREY | DerivedLuma | n/a | 32x32 | 1 | 9.85 us | 9 | 103.96 | 9.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | R8 | Native | n/a | 32x32 | 1 | 59.87 us | 58 | 17.10 | 59.87 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | R8 | GREY | Native | n/a | 32x32 | 1 | 40.73 us | 39 | 25.14 | 40.73 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | R8 | Native | n/a | 32x32 | 1 | 40.53 us | 39 | 25.26 | 40.53 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | GREY | GREY | Native | n/a | 32x32 | 1 | 40.48 us | 39 | 25.30 | 40.48 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | R8 | Native | n/a | 32x32 | 1 | 40.44 us | 39 | 25.32 | 40.44 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | NV12 | GREY | Native | n/a | 32x32 | 1 | 40.47 us | 39 | 25.30 | 40.47 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 39.53 us | 38 | 25.90 | 39.53 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 32x32 | 1 | 39.44 us | 38 | 25.96 | 39.44 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 73.06 us | 71 | 14.02 | 73.06 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 66.71 us | 65 | 15.35 | 66.71 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 66.66 us | 65 | 15.36 | 66.66 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 67.91 us | 66 | 15.08 | 67.91 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 66.47 us | 64 | 15.41 | 66.47 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 66.28 us | 64 | 15.45 | 66.28 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 66.42 us | 64 | 15.42 | 66.42 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 66.29 us | 64 | 15.45 | 66.29 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 68.97 us | 67 | 14.85 | 68.97 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 32x32 | 1 | 68.84 us | 67 | 14.87 | 68.84 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 66.39 us | 64 | 15.42 | 66.39 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_mean | box-window local mean adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 32x32 | 1 | 71.77 us | 70 | 14.27 | 71.77 us | 128 B | 0.12 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | R8 | Native | n/a | 32x32 | 1 | 49.48 us | 48 | 20.69 | 49.48 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | GREY | Native | n/a | 32x32 | 1 | 48.53 us | 47 | 21.10 | 48.53 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | R8 | Native | n/a | 32x32 | 1 | 48.36 us | 47 | 21.17 | 48.36 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | GREY | Native | n/a | 32x32 | 1 | 48.42 us | 47 | 21.15 | 48.42 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | R8 | Native | n/a | 32x32 | 1 | 48.80 us | 47 | 20.98 | 48.80 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | GREY | Native | n/a | 32x32 | 1 | 48.95 us | 47 | 20.92 | 48.95 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 48.11 us | 46 | 21.28 | 48.11 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 32x32 | 1 | 48.13 us | 47 | 21.28 | 48.13 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 76.55 us | 74 | 13.38 | 76.55 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 76.31 us | 74 | 13.42 | 76.31 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 76.29 us | 74 | 13.42 | 76.29 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 76.21 us | 74 | 13.44 | 76.21 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 79.35 us | 77 | 12.90 | 79.35 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 74.59 us | 72 | 13.73 | 74.59 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 73.92 us | 72 | 13.85 | 73.92 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 71.63 us | 69 | 14.30 | 71.63 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 74.00 us | 72 | 13.84 | 74.00 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 32x32 | 1 | 73.96 us | 72 | 13.85 | 73.96 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 71.76 us | 70 | 14.27 | 71.76 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 32x32 | 1 | 72.07 us | 70 | 14.21 | 72.07 us | 256 B | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | R8 | Native | n/a | 32x32 | 1 | 6.91 us | 6 | 148.19 | 6.91 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | GREY | Native | n/a | 32x32 | 1 | 6.18 us | 6 | 165.70 | 6.18 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | R8 | Native | n/a | 32x32 | 1 | 6.10 us | 5 | 167.84 | 6.10 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | GREY | Native | n/a | 32x32 | 1 | 6.05 us | 5 | 169.26 | 6.05 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | R8 | Native | n/a | 32x32 | 1 | 6.18 us | 6 | 165.70 | 6.18 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | GREY | Native | n/a | 32x32 | 1 | 6.22 us | 6 | 164.63 | 6.22 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 5.98 us | 5 | 171.24 | 5.98 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | GREY | DerivedLuma | n/a | 32x32 | 1 | 5.94 us | 5 | 172.39 | 5.94 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.00 us | 9 | 102.40 | 10.00 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 9.67 us | 9 | 105.89 | 9.67 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.53 us | 9 | 107.45 | 9.53 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 9.52 us | 9 | 107.56 | 9.52 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.60 us | 9 | 106.66 | 9.60 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 9.44 us | 9 | 108.47 | 9.44 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.50 us | 9 | 107.79 | 9.50 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 9.34 us | 9 | 109.64 | 9.34 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.75 us | 9 | 105.03 | 9.75 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | GREY | DerivedLuma | n/a | 32x32 | 1 | 9.66 us | 9 | 106.00 | 9.66 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.50 us | 9 | 107.79 | 9.50 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | GREY | DerivedLuma | n/a | 32x32 | 1 | 9.42 us | 9 | 108.69 | 9.42 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | R8 | Native | n/a | 32x32 | 1 | 6.21 us | 6 | 164.90 | 6.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | R8 | GREY | Native | n/a | 32x32 | 1 | 5.76 us | 5 | 177.78 | 5.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | R8 | Native | n/a | 32x32 | 1 | 5.74 us | 5 | 178.40 | 5.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | GREY | GREY | Native | n/a | 32x32 | 1 | 5.69 us | 5 | 179.96 | 5.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | R8 | Native | n/a | 32x32 | 1 | 5.65 us | 5 | 181.24 | 5.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | NV12 | GREY | Native | n/a | 32x32 | 1 | 5.60 us | 5 | 182.86 | 5.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 5.72 us | 5 | 179.02 | 5.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | YUYV | GREY | DerivedLuma | n/a | 32x32 | 1 | 5.59 us | 5 | 183.15 | 5.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.78 us | 10 | 94.99 | 10.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 10.66 us | 10 | 96.06 | 10.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.63 us | 10 | 96.33 | 10.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGB3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 10.58 us | 10 | 96.79 | 10.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.15 us | 9 | 100.89 | 10.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGR3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 10.05 us | 9 | 101.89 | 10.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.12 us | 9 | 101.19 | 10.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 10.08 us | 9 | 101.59 | 10.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.76 us | 10 | 95.17 | 10.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | RGBA | GREY | DerivedLuma | n/a | 32x32 | 1 | 10.61 us | 10 | 96.50 | 10.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 10.25 us | 10 | 99.90 | 10.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_triangle | Zack-Rogers-Latt triangle histogram threshold | BGRA | GREY | DerivedLuma | n/a | 32x32 | 1 | 10.07 us | 9 | 101.69 | 10.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | R8 | R8 | Native | n/a | 32x32 | 1 | 54.19 us | 52 | 18.90 | 54.19 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | R8 | GREY | Native | n/a | 32x32 | 1 | 53.49 us | 52 | 19.14 | 53.49 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | R8 | Native | n/a | 32x32 | 1 | 53.45 us | 52 | 19.16 | 53.45 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | GREY | Native | n/a | 32x32 | 1 | 53.28 us | 52 | 19.22 | 53.28 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | R8 | Native | n/a | 32x32 | 1 | 66.11 us | 64 | 15.49 | 66.11 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | GREY | Native | n/a | 32x32 | 1 | 53.69 us | 52 | 19.07 | 53.69 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 53.20 us | 51 | 19.25 | 53.20 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 32x32 | 1 | 52.81 us | 51 | 19.39 | 52.81 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 55.55 us | 54 | 18.43 | 55.55 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 57.50 us | 56 | 17.81 | 57.50 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 57.70 us | 56 | 17.75 | 57.70 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 57.62 us | 56 | 17.77 | 57.62 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 56.18 us | 54 | 18.23 | 56.18 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 55.98 us | 54 | 18.29 | 55.98 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 55.88 us | 54 | 18.32 | 55.88 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 56.04 us | 54 | 18.27 | 56.04 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 57.80 us | 56 | 17.72 | 57.80 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 32x32 | 1 | 57.72 us | 56 | 17.74 | 57.72 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 56.27 us | 54 | 18.20 | 56.27 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 32x32 | 1 | 56.03 us | 54 | 18.28 | 56.03 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | R8 | Native | n/a | 32x32 | 1 | 51.42 us | 50 | 19.91 | 51.42 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | GREY | Native | n/a | 32x32 | 1 | 50.88 us | 49 | 20.13 | 50.88 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | R8 | Native | n/a | 32x32 | 1 | 51.90 us | 50 | 19.73 | 51.90 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | GREY | Native | n/a | 32x32 | 1 | 51.87 us | 50 | 19.74 | 51.87 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | R8 | Native | n/a | 32x32 | 1 | 52.06 us | 50 | 19.67 | 52.06 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | GREY | Native | n/a | 32x32 | 1 | 52.06 us | 50 | 19.67 | 52.06 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 51.13 us | 49 | 20.03 | 51.13 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 32x32 | 1 | 50.98 us | 49 | 20.09 | 50.98 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 57.10 us | 55 | 17.93 | 57.10 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 57.02 us | 55 | 17.96 | 57.02 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 56.86 us | 55 | 18.01 | 56.86 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 56.74 us | 55 | 18.05 | 56.74 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 60.99 us | 59 | 16.79 | 60.99 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 55.19 us | 53 | 18.55 | 55.19 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 55.12 us | 53 | 18.58 | 55.12 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 57.66 us | 56 | 17.76 | 57.66 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 56.82 us | 55 | 18.02 | 56.82 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 32x32 | 1 | 57.23 us | 55 | 17.89 | 57.23 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 55.63 us | 54 | 18.41 | 55.63 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 32x32 | 1 | 55.47 us | 54 | 18.46 | 55.47 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | R8 | R8 | Native | n/a | 32x32 | 1 | 450 ns | 0 | 2275.56 | 450 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| invert | in-place mask inversion | GREY | GREY | Native | n/a | 32x32 | 1 | 330 ns | 0 | 3103.03 | 330 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | R8 | Native | n/a | 32x32 | 1 | 2.34 us | 2 | 437.61 | 2.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | R8 | GREY | Native | n/a | 32x32 | 1 | 1.85 us | 1 | 553.51 | 1.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | R8 | Native | n/a | 32x32 | 1 | 1.84 us | 1 | 556.52 | 1.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | GREY | GREY | Native | n/a | 32x32 | 1 | 1.79 us | 1 | 572.07 | 1.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | R8 | Native | n/a | 32x32 | 1 | 1.87 us | 1 | 547.59 | 1.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | NV12 | GREY | Native | n/a | 32x32 | 1 | 1.84 us | 1 | 556.52 | 1.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 2.30 us | 2 | 445.22 | 2.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | YUYV | GREY | DerivedLuma | n/a | 32x32 | 1 | 2.11 us | 2 | 485.31 | 2.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 3.75 us | 3 | 273.07 | 3.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 3.52 us | 3 | 290.91 | 3.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 3.54 us | 3 | 289.27 | 3.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGB3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 3.43 us | 3 | 298.54 | 3.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 3.57 us | 3 | 286.83 | 3.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGR3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 3.46 us | 3 | 295.95 | 3.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 3.57 us | 3 | 286.83 | 3.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 3.51 us | 3 | 291.74 | 3.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 3.57 us | 3 | 286.83 | 3.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | RGBA | GREY | DerivedLuma | n/a | 32x32 | 1 | 3.46 us | 3 | 295.95 | 3.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 3.59 us | 3 | 285.24 | 3.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_luma_arithmetic | two-source luma arithmetic with optional threshold | BGRA | GREY | DerivedLuma | n/a | 32x32 | 1 | 3.55 us | 3 | 288.45 | 3.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | R8 | R8 | Native | n/a | 32x32 | 1 | 2.04 us | 1 | 501.96 | 2.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| combine | binary mask combine | GREY | GREY | Native | n/a | 32x32 | 1 | 1.78 us | 1 | 575.28 | 1.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | 3x3 rectangular binary morphology open | R8 | R8 | Native | n/a | 32x32 | 1 | 4.94 us | 4 | 207.29 | 4.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| morphology | 3x3 rectangular binary morphology open | GREY | GREY | Native | n/a | 32x32 | 1 | 4.25 us | 4 | 240.94 | 4.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | centered 3x3 ternary hit-or-miss transform | R8 | R8 | Native | n/a | 32x32 | 1 | 4.48 us | 4 | 228.57 | 4.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hit_or_miss | centered 3x3 ternary hit-or-miss transform | GREY | GREY | Native | n/a | 32x32 | 1 | 4.05 us | 3 | 252.84 | 4.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative geodesic morphological reconstruction | R8 | R8 | Native | n/a | 32x32 | 1 | 2.46 us | 2 | 416.26 | 2.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| reconstruct_morphology | iterative geodesic morphological reconstruction | GREY | GREY | Native | n/a | 32x32 | 1 | 2.03 us | 1 | 504.43 | 2.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | run-length connected component labeling | R8 | R8 | Native | n/a | 32x32 | 1 | 3.64 us | 3 | 281.32 | 3.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_components | run-length connected component labeling | GREY | GREY | Native | n/a | 32x32 | 1 | 2.52 us | 2 | 406.35 | 2.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | R8 | R8 | Native | n/a | 32x32 | 1 | 2.39 us | 2 | 428.45 | 2.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | GREY | GREY | Native | n/a | 32x32 | 1 | 1.96 us | 1 | 522.45 | 1.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | R8 | R8 | Native | n/a | 32x32 | 1 | 3.16 us | 3 | 324.05 | 3.16 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill_holes | background flood-fill hole filling | GREY | GREY | Native | n/a | 32x32 | 1 | 2.40 us | 2 | 426.67 | 2.40 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | run-length 4-connected border component removal | R8 | R8 | Native | n/a | 32x32 | 1 | 3.46 us | 3 | 295.95 | 3.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | run-length 4-connected border component removal | GREY | GREY | Native | n/a | 32x32 | 1 | 2.36 us | 2 | 433.90 | 2.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 32x32 | 1 | 17.10 us | 16 | 59.88 | 17.10 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 32x32 | 1 | 16.39 us | 16 | 62.48 | 16.39 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | R8 | Native | n/a | 32x32 | 1 | 20.81 us | 20 | 49.21 | 20.81 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | R8 | GREY | Native | n/a | 32x32 | 1 | 19.73 us | 19 | 51.90 | 19.73 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | R8 | Native | n/a | 32x32 | 1 | 18.78 us | 18 | 54.53 | 18.78 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | GREY | GREY | Native | n/a | 32x32 | 1 | 18.56 us | 18 | 55.17 | 18.56 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | R8 | Native | n/a | 32x32 | 1 | 18.84 us | 18 | 54.35 | 18.84 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | NV12 | GREY | Native | n/a | 32x32 | 1 | 18.78 us | 18 | 54.53 | 18.78 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 12.31 us | 12 | 83.18 | 12.31 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | YUYV | GREY | DerivedLuma | n/a | 32x32 | 1 | 11.48 us | 11 | 89.20 | 11.48 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 9.74 us | 9 | 105.13 | 9.74 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 8.49 us | 8 | 120.61 | 8.49 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 8.39 us | 8 | 122.05 | 8.39 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGB3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 8.39 us | 8 | 122.04 | 8.39 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 8.71 us | 8 | 117.57 | 8.71 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGR3 | GREY | DerivedLuma | n/a | 32x32 | 1 | 8.40 us | 8 | 121.90 | 8.40 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 8.46 us | 8 | 121.03 | 8.46 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BG24 | GREY | DerivedLuma | n/a | 32x32 | 1 | 8.25 us | 8 | 124.12 | 8.25 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 8.57 us | 8 | 119.49 | 8.57 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | RGBA | GREY | DerivedLuma | n/a | 32x32 | 1 | 8.29 us | 8 | 123.52 | 8.29 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 8.48 us | 8 | 120.75 | 8.48 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flood_fill_luma_tolerance | seeded 4-connected luma tolerance flood fill | BGRA | GREY | DerivedLuma | n/a | 32x32 | 1 | 8.10 us | 7 | 126.40 | 8.10 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | two-pass city-block L1 distance transform | R8 | R8 | Native | n/a | 32x32 | 1 | 4.76 us | 4 | 215.13 | 4.76 us | 4.00 KiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | two-pass city-block L1 distance transform | GREY | GREY | Native | n/a | 32x32 | 1 | 4.11 us | 4 | 249.15 | 4.11 us | 4.00 KiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | run-length component max-area foreground cleanup | R8 | R8 | Native | n/a | 32x32 | 1 | 4.16 us | 4 | 246.15 | 4.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_noise | run-length component max-area foreground cleanup | GREY | GREY | Native | n/a | 32x32 | 1 | 3.81 us | 3 | 268.77 | 3.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | R8 | R8 | Native | n/a | 32x32 | 1 | 6.96 us | 6 | 147.13 | 6.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | GREY | GREY | Native | n/a | 32x32 | 1 | 5.69 us | 5 | 179.96 | 5.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher exact L2 EDT watershed seed preparation | R8 | R8 | Native | n/a | 32x32 | 1 | 20.25 us | 19 | 50.57 | 20.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher exact L2 EDT watershed seed preparation | GREY | GREY | Native | n/a | 32x32 | 1 | 19.50 us | 19 | 52.51 | 19.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image 3x3 majority filter | R8 | R8 | Native | n/a | 32x32 | 1 | 4.29 us | 4 | 238.69 | 4.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image 3x3 majority filter | GREY | GREY | Native | n/a | 32x32 | 1 | 3.91 us | 3 | 261.89 | 3.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | R8 | R8 | Native | n/a | 32x32 | 1 | 4.01 us | 3 | 255.36 | 4.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | GREY | GREY | Native | n/a | 32x32 | 1 | 3.95 us | 3 | 259.24 | 3.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 32x32 | 1 | 117.16 us | 114 | 8.74 | 117.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 32x32 | 1 | 112.04 us | 109 | 9.14 | 112.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 32x32 | 1 | 86.66 us | 84 | 11.82 | 86.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 32x32 | 1 | 85.92 us | 83 | 11.92 | 85.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | 3x3 rectangular morphological-gradient mask gate | R8 | R8 | Native | n/a | 32x32 | 1 | 5.47 us | 5 | 187.20 | 5.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gate_by_gradient | 3x3 rectangular morphological-gradient mask gate | GREY | GREY | Native | n/a | 32x32 | 1 | 4.74 us | 4 | 216.03 | 4.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | R8 | R8 | Native | n/a | 32x32 | 1 | 560 ns | 0 | 1828.57 | 560 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| copy | mask copy | GREY | GREY | Native | n/a | 32x32 | 1 | 570 ns | 0 | 1796.49 | 570 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | R8 | R8 | Native | n/a | 32x32 | 1 | 420 ns | 0 | 2438.10 | 420 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fill | mask fill | GREY | GREY | Native | n/a | 32x32 | 1 | 290 ns | 0 | 3531.03 | 290 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | R8 | R8 | Native | n/a | 32x32 | 1 | 1.37 us | 1 | 747.45 | 1.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_sparse | sparse mask value application | GREY | GREY | Native | n/a | 32x32 | 1 | 1.22 us | 1 | 839.34 | 1.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
