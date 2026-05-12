# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.12 ms | 1 | 503.81 | 41.16 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.20 ms | 2 | 494.11 | 41.97 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.13 ms | 1 | 502.48 | 41.27 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.18 ms | 2 | 496.02 | 41.80 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.15 ms | 2 | 499.26 | 41.53 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.27 ms | 2 | 485.86 | 42.68 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.24 ms | 2 | 488.51 | 42.45 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.21 ms | 2 | 492.50 | 42.10 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.84 ms | 3 | 264.35 | 78.44 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 8.04 ms | 3 | 257.91 | 80.40 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 8.36 ms | 4 | 248.16 | 83.56 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 8.32 ms | 4 | 249.24 | 83.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.78 ms | 3 | 266.66 | 77.76 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.71 ms | 3 | 268.88 | 77.12 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.66 ms | 3 | 270.80 | 76.57 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.61 ms | 3 | 272.33 | 76.14 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.87 ms | 3 | 263.60 | 78.67 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.93 ms | 3 | 261.46 | 79.31 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.52 ms | 3 | 275.71 | 75.21 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.84 ms | 3 | 264.51 | 78.39 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1179.08 | 17.59 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.79 ms | 0 | 1156.31 | 17.93 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1173.69 | 17.67 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1183.52 | 17.52 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 711.38 | 29.15 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.01 ms | 1 | 688.09 | 30.14 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 704.87 | 29.42 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.98 ms | 1 | 695.11 | 29.83 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 699.94 | 29.63 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.88 ms | 1 | 719.02 | 28.84 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 591.75 us | 0 | 3504.20 | 5.92 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 601.04 us | 0 | 3450.01 | 6.01 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 603.37 us | 0 | 3436.72 | 6.03 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 680.56 us | 0 | 3046.92 | 6.81 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1010.70 | 20.52 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1024.00 | 20.25 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1056.18 | 19.63 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1005.24 | 20.63 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 997.93 | 20.78 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1004.25 | 20.65 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.93 ms | 4 | 208.82 | 99.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.82 ms | 4 | 211.23 | 98.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.85 ms | 4 | 210.55 | 98.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.13 ms | 4 | 204.66 | 101.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.31 ms | 9 | 102.08 | 203.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.27 ms | 9 | 102.30 | 202.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.80 ms | 10 | 99.68 | 208.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.04 ms | 9 | 103.50 | 200.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 19.62 ms | 9 | 105.66 | 196.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 19.36 ms | 9 | 107.09 | 193.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.40 ms | 2 | 471.68 | 43.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 470.68 | 44.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.76 | 45.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.61 ms | 2 | 449.35 | 46.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.69 ms | 13 | 72.27 | 286.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 29.02 ms | 13 | 71.44 | 290.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.21 ms | 13 | 73.50 | 282.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.39 ms | 13 | 73.04 | 283.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 29.01 ms | 13 | 71.48 | 290.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.79 ms | 13 | 72.03 | 287.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.82 ms | 3 | 265.08 | 78.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.66 ms | 3 | 270.61 | 76.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.82 ms | 3 | 265.31 | 78.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.83 ms | 3 | 264.99 | 78.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.98 ms | 5 | 188.77 | 109.85 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.47 ms | 5 | 198.10 | 104.67 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.49 ms | 5 | 197.61 | 104.93 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.83 ms | 4 | 211.05 | 98.25 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.94 ms | 5 | 189.52 | 109.41 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.12 | 117.74 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.55 ms | 4 | 242.43 | 85.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.40 | 84.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.61 ms | 4 | 240.85 | 86.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.49 | 84.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.14 ms | 5 | 186.12 | 111.41 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.42 ms | 5 | 181.60 | 114.18 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.78 ms | 5 | 192.28 | 107.84 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.79 ms | 5 | 192.21 | 107.88 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.45 ms | 5 | 181.06 | 114.52 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.48 | 110.60 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.81 ms | 4 | 235.36 | 88.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.76 ms | 4 | 236.65 | 87.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.93 ms | 4 | 208.82 | 99.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.98 ms | 4 | 231.01 | 89.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.07 ms | 6 | 158.66 | 130.69 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.90 ms | 6 | 160.75 | 128.99 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.87 ms | 6 | 161.16 | 128.67 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.80 ms | 6 | 162.00 | 128.00 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.34 ms | 6 | 155.45 | 133.39 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.85 ms | 6 | 161.41 | 128.47 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 20.29 ms | 9 | 102.20 | 202.90 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 20.66 ms | 9 | 100.39 | 206.56 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 20.58 ms | 9 | 100.77 | 205.78 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.95 ms | 10 | 98.96 | 209.55 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 23.72 ms | 11 | 87.41 | 237.22 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 23.46 ms | 11 | 88.39 | 234.59 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 23.40 ms | 11 | 88.63 | 233.96 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 23.38 ms | 11 | 88.70 | 233.77 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 24.13 ms | 11 | 85.93 | 241.31 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 24.74 ms | 11 | 83.80 | 247.44 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 10.44 ms | 5 | 198.69 | 104.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 10.49 ms | 5 | 197.72 | 104.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 10.50 ms | 5 | 197.48 | 105.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.16 ms | 4 | 204.16 | 101.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.45 ms | 9 | 101.42 | 204.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.65 ms | 9 | 100.43 | 206.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 21.34 ms | 10 | 97.18 | 213.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 21.55 ms | 10 | 96.20 | 215.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 20.63 ms | 9 | 100.52 | 206.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 21.32 ms | 10 | 97.28 | 213.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 699.36 | 29.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 702.03 | 29.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.17 ms | 1 | 654.02 | 31.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 730.96 | 28.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.82 ms | 1 | 734.69 | 28.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 732.80 | 28.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 996.40 us | 0 | 2081.10 | 9.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 969.24 us | 0 | 2139.42 | 9.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 995.76 us | 0 | 2082.43 | 9.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 12.82 ms | 6 | 161.75 | 128.20 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 12.94 ms | 6 | 160.23 | 129.41 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 13.02 ms | 6 | 159.22 | 130.24 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.25 ms | 6 | 156.45 | 132.54 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 16.48 ms | 7 | 125.84 | 164.78 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 14.77 ms | 7 | 140.36 | 147.73 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 15.01 ms | 7 | 138.13 | 150.12 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 14.73 ms | 7 | 140.80 | 147.27 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 14.29 ms | 6 | 145.14 | 142.87 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 14.48 ms | 6 | 143.16 | 144.85 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 585.25 us | 0 | 3543.11 | 5.85 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 577.76 us | 0 | 3589.01 | 5.78 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 597.41 us | 0 | 3470.98 | 5.97 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 683.16 us | 0 | 3035.31 | 6.83 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 ms | 0 | 1017.02 | 20.39 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1002.58 | 20.68 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1019.16 | 20.35 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1049.09 | 19.77 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1037.90 | 19.98 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1001.29 | 20.71 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 648.23 us | 0 | 3198.87 | 6.48 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 646.76 us | 0 | 3206.14 | 6.47 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 684.04 us | 0 | 3031.38 | 6.84 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 741.97 us | 0 | 2794.71 | 7.42 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.13 ms | 1 | 974.92 | 21.27 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.12 ms | 1 | 977.75 | 21.21 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 ms | 0 | 1015.18 | 20.43 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.11 ms | 1 | 981.24 | 21.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.12 ms | 1 | 975.85 | 21.25 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.10 ms | 1 | 987.64 | 21.00 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.33 ms | 1 | 622.52 | 33.31 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.32 ms | 1 | 624.83 | 33.19 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 639.59 | 32.42 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.31 ms | 1 | 626.29 | 33.11 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 452.24 | 45.85 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.67 ms | 2 | 444.17 | 46.68 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.64 ms | 2 | 447.07 | 46.38 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.69 ms | 2 | 442.48 | 46.86 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.77 ms | 2 | 434.85 | 47.69 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 452.19 | 45.86 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.50 ms | 3 | 276.66 | 74.95 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.51 ms | 3 | 276.26 | 75.06 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.10 | 75.38 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.45 ms | 3 | 278.29 | 74.51 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.11 ms | 6 | 158.17 | 131.10 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.55 ms | 6 | 153.05 | 135.49 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.44 ms | 5 | 166.75 | 124.36 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.58 ms | 6 | 164.87 | 125.77 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.48 ms | 6 | 153.79 | 134.83 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.66 ms | 6 | 163.82 | 126.58 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.25 ms | 4 | 224.20 | 92.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.27 ms | 4 | 223.70 | 92.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.00 ms | 4 | 230.47 | 89.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 849.73 us | 0 | 2440.30 | 8.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 800.20 us | 0 | 2591.36 | 8.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 808.19 us | 0 | 2565.72 | 8.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 829.42 us | 0 | 2500.06 | 8.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.39 ms | 4 | 247.12 | 83.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.39 ms | 4 | 247.07 | 83.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.86 ms | 3 | 302.31 | 68.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.82 ms | 3 | 304.11 | 68.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.39 ms | 3 | 280.61 | 73.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.89 ms | 3 | 300.83 | 68.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 949.72 us | 0 | 2183.38 | 9.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 925.79 us | 0 | 2239.82 | 9.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 919.41 us | 0 | 2255.36 | 9.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1241.87 | 16.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1241.11 | 16.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.44 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.29 ms | 1 | 630.53 | 32.89 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.30 ms | 1 | 628.66 | 32.98 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.26 ms | 1 | 636.23 | 32.59 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.37 ms | 1 | 614.96 | 33.72 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.36 ms | 1 | 617.78 | 33.57 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.32 ms | 1 | 625.31 | 33.16 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.35 ms | 1 | 618.46 | 33.53 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.32 ms | 1 | 625.46 | 33.15 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.32 ms | 1 | 623.67 | 33.25 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.36 ms | 1 | 617.20 | 33.60 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.37 ms | 1 | 615.96 | 33.66 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.32 ms | 1 | 624.57 | 33.20 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.29 ms | 1 | 631.23 | 32.85 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.42 ms | 1 | 605.49 | 34.25 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.32 ms | 1 | 624.98 | 33.18 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 601.06 | 34.50 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.32 ms | 1 | 623.77 | 33.24 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.41 ms | 1 | 607.86 | 34.11 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 596.79 | 34.75 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.31 ms | 1 | 626.17 | 33.12 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.17 ms | 2 | 400.78 | 51.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 5.23 ms | 2 | 396.21 | 52.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 5.26 ms | 2 | 393.95 | 52.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
