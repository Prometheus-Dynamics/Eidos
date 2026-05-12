# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.17 ms | 2 | 496.73 | 41.74 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.17 ms | 2 | 497.84 | 41.65 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.35 ms | 2 | 477.01 | 43.47 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.17 ms | 2 | 496.96 | 41.73 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.17 ms | 2 | 497.71 | 41.66 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.22 ms | 2 | 491.42 | 42.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.32 ms | 2 | 479.91 | 43.21 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.45 ms | 2 | 466.15 | 44.48 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.87 ms | 3 | 263.35 | 78.74 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.92 ms | 3 | 261.75 | 79.22 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.64 ms | 3 | 271.28 | 76.44 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.57 ms | 3 | 273.79 | 75.74 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.62 ms | 3 | 272.16 | 76.19 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.76 ms | 3 | 267.32 | 77.57 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.67 ms | 3 | 270.51 | 76.66 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.77 ms | 3 | 266.81 | 77.72 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.82 ms | 3 | 265.15 | 78.21 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 8.06 ms | 3 | 257.29 | 80.59 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.82 ms | 3 | 265.26 | 78.17 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.72 ms | 3 | 268.46 | 77.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1180.12 | 17.57 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1188.43 | 17.45 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1198.51 | 17.30 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1197.58 | 17.31 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 722.10 | 28.72 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 722.42 | 28.70 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 722.25 | 28.71 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 706.74 | 29.34 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 718.15 | 28.87 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 708.52 | 29.27 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 555.01 us | 0 | 3736.12 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 563.33 us | 0 | 3680.96 | 5.63 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 560.75 us | 0 | 3697.91 | 5.61 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 680.74 us | 0 | 3046.10 | 6.81 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1047.49 | 19.80 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1045.33 | 19.84 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1040.99 | 19.92 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1059.01 | 19.58 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1070.60 | 19.37 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1065.76 | 19.46 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.70 ms | 4 | 213.88 | 96.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.61 ms | 4 | 215.76 | 96.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.68 ms | 4 | 214.27 | 96.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.75 ms | 4 | 212.78 | 97.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.29 ms | 9 | 102.18 | 202.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.43 ms | 9 | 101.48 | 204.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.26 ms | 9 | 102.36 | 202.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.09 ms | 9 | 103.23 | 200.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 19.85 ms | 9 | 104.45 | 198.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.16 ms | 9 | 102.88 | 201.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 18.25 ms | 8 | 113.60 | 182.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 18.23 ms | 8 | 113.77 | 182.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 18.33 ms | 8 | 113.12 | 183.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.98 ms | 6 | 148.38 | 139.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 27.94 ms | 13 | 74.21 | 279.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 29.23 ms | 14 | 70.94 | 292.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 29.06 ms | 14 | 71.37 | 290.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.72 ms | 13 | 72.21 | 287.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 29.03 ms | 13 | 71.43 | 290.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.73 ms | 13 | 72.17 | 287.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 13.54 ms | 6 | 153.16 | 135.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 13.03 ms | 6 | 159.20 | 130.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 12.84 ms | 6 | 161.54 | 128.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.52 ms | 6 | 165.65 | 125.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.63 ms | 5 | 195.07 | 106.30 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.50 ms | 5 | 197.40 | 105.05 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.45 ms | 5 | 198.51 | 104.46 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.55 ms | 5 | 196.48 | 105.54 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.78 ms | 5 | 192.42 | 107.77 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.12 ms | 4 | 204.90 | 101.20 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 12.70 ms | 6 | 163.28 | 127.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 12.66 ms | 6 | 163.76 | 126.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 12.75 ms | 6 | 162.66 | 127.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.46 ms | 6 | 166.38 | 124.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.07 ms | 5 | 187.38 | 110.66 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.01 ms | 5 | 188.36 | 110.08 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.62 ms | 5 | 195.23 | 106.22 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.44 ms | 5 | 198.56 | 104.43 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.37 ms | 5 | 182.32 | 113.73 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.49 ms | 5 | 197.74 | 104.86 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 15.08 ms | 7 | 137.52 | 150.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 15.29 ms | 7 | 135.66 | 152.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 15.46 ms | 7 | 134.15 | 154.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 14.85 ms | 7 | 139.61 | 148.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.29 ms | 6 | 155.99 | 132.94 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.32 ms | 6 | 155.65 | 133.22 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.84 ms | 6 | 161.45 | 128.44 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.55 ms | 6 | 165.17 | 125.54 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.23 ms | 6 | 156.68 | 132.35 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.69 ms | 6 | 163.39 | 126.91 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 25.34 ms | 12 | 81.85 | 253.35 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 25.95 ms | 12 | 79.92 | 259.45 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 25.34 ms | 12 | 81.84 | 253.37 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 25.84 ms | 12 | 80.26 | 258.37 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 24.78 ms | 11 | 83.69 | 247.76 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 24.71 ms | 11 | 83.92 | 247.08 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 24.15 ms | 11 | 85.88 | 241.46 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 23.69 ms | 11 | 87.54 | 236.88 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 24.81 ms | 11 | 83.58 | 248.09 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 24.21 ms | 11 | 85.64 | 242.14 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 10.77 ms | 5 | 192.61 | 107.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 10.74 ms | 5 | 193.01 | 107.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 10.70 ms | 5 | 193.85 | 106.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.09 ms | 4 | 205.53 | 100.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.90 ms | 10 | 99.20 | 209.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 21.04 ms | 10 | 98.56 | 210.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 21.49 ms | 10 | 96.47 | 214.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 21.60 ms | 10 | 96.02 | 215.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.62 ms | 9 | 100.56 | 206.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.91 ms | 10 | 99.18 | 209.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 715.68 | 28.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.78 ms | 1 | 745.64 | 27.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.77 ms | 1 | 748.45 | 27.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.79 ms | 1 | 743.60 | 27.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.78 ms | 1 | 744.90 | 27.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.81 ms | 1 | 738.40 | 28.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 906.66 us | 0 | 2287.08 | 9.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 905.08 us | 0 | 2291.06 | 9.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 901.00 us | 0 | 2301.44 | 9.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 12.48 ms | 6 | 166.20 | 124.76 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 12.65 ms | 6 | 163.90 | 126.51 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 12.52 ms | 6 | 165.66 | 125.17 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.97 ms | 6 | 159.94 | 129.65 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 14.08 ms | 6 | 147.25 | 140.82 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 14.34 ms | 6 | 144.64 | 143.37 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 14.13 ms | 6 | 146.73 | 141.32 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 14.13 ms | 6 | 146.78 | 141.27 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 14.01 ms | 6 | 147.99 | 140.12 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 14.17 ms | 6 | 146.31 | 141.72 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 569.73 us | 0 | 3639.64 | 5.70 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 586.38 us | 0 | 3536.25 | 5.86 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 579.07 us | 0 | 3580.92 | 5.79 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 649.90 us | 0 | 3190.64 | 6.50 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1048.23 | 19.78 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1052.18 | 19.71 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1045.12 | 19.84 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1058.20 | 19.60 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1051.94 | 19.71 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1043.91 | 19.86 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 651.67 us | 0 | 3181.98 | 6.52 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 645.49 us | 0 | 3212.46 | 6.45 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 645.19 us | 0 | 3213.92 | 6.45 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 708.13 us | 0 | 2928.27 | 7.08 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1020.44 | 20.32 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1011.74 | 20.50 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.09 ms | 1 | 992.02 | 20.90 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1027.25 | 20.19 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1024.53 | 20.24 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1024.68 | 20.24 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.32 ms | 1 | 624.65 | 33.20 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.27 ms | 1 | 633.45 | 32.74 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 609.66 | 34.01 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.31 ms | 1 | 625.94 | 33.13 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.64 ms | 2 | 447.27 | 46.36 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 459.17 | 45.16 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 457.11 | 45.36 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.72 ms | 2 | 439.72 | 47.16 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.57 ms | 2 | 453.92 | 45.68 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.61 ms | 2 | 449.68 | 46.11 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 294.82 | 70.34 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.15 ms | 3 | 289.88 | 71.53 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.94 ms | 3 | 298.60 | 69.44 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.15 ms | 3 | 289.81 | 71.55 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.11 ms | 6 | 158.12 | 131.14 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.77 ms | 6 | 162.35 | 127.72 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.92 ms | 5 | 174.02 | 119.16 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.91 ms | 5 | 174.07 | 119.12 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.80 ms | 6 | 162.01 | 128.00 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.78 ms | 5 | 176.00 | 117.82 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.81 ms | 4 | 235.33 | 88.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.89 ms | 4 | 233.35 | 88.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.81 ms | 4 | 235.37 | 88.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 59.47 ms | 28 | 34.87 | 594.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 60.16 ms | 29 | 34.47 | 601.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 59.91 ms | 28 | 34.61 | 599.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 60.02 ms | 28 | 34.55 | 600.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 70.20 ms | 33 | 29.54 | 702.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 67.02 ms | 32 | 30.94 | 670.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 68.51 ms | 33 | 30.27 | 685.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 67.30 ms | 32 | 30.81 | 672.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 68.16 ms | 32 | 30.42 | 681.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 67.25 ms | 32 | 30.83 | 672.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 898.03 us | 0 | 2309.06 | 8.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 900.19 us | 0 | 2303.52 | 9.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 894.90 us | 0 | 2317.13 | 8.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.62 ms | 0 | 1277.68 | 16.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.08 | 16.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1253.64 | 16.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.25 ms | 1 | 637.06 | 32.55 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.27 ms | 1 | 634.80 | 32.67 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 639.30 | 32.44 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.30 ms | 1 | 628.56 | 32.99 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 639.49 | 32.43 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.25 ms | 1 | 637.76 | 32.51 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 639.91 | 32.40 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.43 ms | 1 | 604.57 | 34.30 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 639.40 | 32.43 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.27 ms | 1 | 634.74 | 32.67 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.32 ms | 1 | 624.50 | 33.20 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 639.38 | 32.43 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 640.64 | 32.37 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.23 ms | 1 | 641.15 | 32.34 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.23 ms | 1 | 642.85 | 32.26 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 640.00 | 32.40 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 639.30 | 32.44 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.26 ms | 1 | 635.66 | 32.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.33 ms | 1 | 623.60 | 33.25 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.23 ms | 1 | 642.39 | 32.28 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.81 ms | 2 | 431.29 | 48.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 425.25 | 48.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.80 ms | 2 | 431.86 | 48.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
