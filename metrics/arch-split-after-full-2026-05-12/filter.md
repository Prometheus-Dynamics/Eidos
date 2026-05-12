# Eidos filter Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 516.07 | 40.18 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.05 ms | 1 | 511.42 | 40.55 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.06 ms | 1 | 510.23 | 40.64 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.05 ms | 1 | 512.32 | 40.47 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 516.40 | 40.15 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.06 ms | 1 | 510.84 | 40.59 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.02 ms | 1 | 515.60 | 40.22 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.03 ms | 1 | 514.67 | 40.29 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.40 ms | 3 | 280.07 | 74.04 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.40 ms | 3 | 280.16 | 74.02 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.43 ms | 3 | 279.18 | 74.27 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.39 ms | 3 | 280.54 | 73.92 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.36 ms | 3 | 281.84 | 73.57 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.51 ms | 3 | 275.98 | 75.14 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.49 ms | 3 | 276.74 | 74.93 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 282.86 | 73.31 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.38 ms | 3 | 281.13 | 73.76 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.90 ms | 3 | 262.64 | 78.95 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.61 ms | 3 | 272.38 | 76.13 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 283.06 | 73.26 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1200.33 | 17.28 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1221.13 | 16.98 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1208.43 | 17.16 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 397.21 us | 0 | 5220.43 | 3.97 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 707.23 | 29.32 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 721.89 | 28.72 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.97 ms | 1 | 698.89 | 29.67 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 732.06 | 28.33 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 730.25 | 28.40 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.88 ms | 1 | 719.21 | 28.83 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 552.54 us | 0 | 3752.84 | 5.53 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 574.53 us | 0 | 3609.18 | 5.75 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 552.35 us | 0 | 3754.17 | 5.52 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 617.99 us | 0 | 3355.39 | 6.18 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.85 | 18.97 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.35 | 18.91 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1100.91 | 18.84 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1098.41 | 18.88 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1097.41 | 18.90 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1082.99 | 19.15 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 847.74 | 24.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.42 ms | 1 | 856.61 | 24.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 865.36 | 23.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.46 ms | 1 | 842.93 | 24.60 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 516.29 | 40.16 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 516.53 | 40.14 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 515.10 | 40.26 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 504.94 | 41.07 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.10 | 40.89 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.51 | 40.94 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.67 ms | 2 | 443.79 | 46.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.66 ms | 2 | 444.64 | 46.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.65 ms | 2 | 446.39 | 46.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.79 ms | 2 | 433.13 | 47.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.40 | 51.92 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.21 ms | 2 | 397.69 | 52.14 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.21 ms | 2 | 398.35 | 52.05 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.64 | 52.02 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.16 ms | 2 | 401.68 | 51.62 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.22 ms | 2 | 397.31 | 52.19 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.33 ms | 3 | 283.00 | 73.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.21 | 73.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.67 ms | 3 | 270.27 | 76.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.63 | 72.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.94 ms | 3 | 261.27 | 79.37 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.92 ms | 3 | 261.68 | 79.24 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.65 ms | 3 | 270.98 | 76.52 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.85 ms | 3 | 264.13 | 78.51 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.60 ms | 3 | 273.00 | 75.96 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.66 ms | 3 | 270.55 | 76.64 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.65 ms | 3 | 271.15 | 76.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.75 ms | 3 | 267.67 | 77.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.00 ms | 3 | 259.05 | 80.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.68 ms | 3 | 269.88 | 76.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.27 ms | 3 | 285.18 | 72.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.22 ms | 3 | 287.10 | 72.23 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.22 ms | 3 | 287.28 | 72.18 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.42 ms | 3 | 279.36 | 74.23 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.42 ms | 3 | 279.55 | 74.18 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.40 ms | 3 | 280.18 | 74.01 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.90 ms | 4 | 233.06 | 88.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.93 ms | 4 | 232.27 | 89.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.02 ms | 4 | 229.85 | 90.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.92 ms | 4 | 232.35 | 89.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.62 ms | 4 | 240.51 | 86.22 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.62 ms | 4 | 240.55 | 86.20 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.70 ms | 4 | 238.21 | 87.05 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.75 ms | 4 | 237.04 | 87.48 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.67 ms | 4 | 239.20 | 86.69 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.71 ms | 4 | 238.19 | 87.06 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 11.34 ms | 5 | 182.78 | 113.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.40 ms | 4 | 220.64 | 93.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.40 ms | 4 | 220.70 | 93.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.31 ms | 4 | 222.81 | 93.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.90 ms | 5 | 190.17 | 109.04 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.93 ms | 5 | 189.72 | 109.30 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.99 ms | 5 | 188.73 | 109.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.94 ms | 5 | 189.50 | 109.42 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.02 ms | 5 | 188.20 | 110.18 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.95 ms | 5 | 189.31 | 109.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 866.56 | 23.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 858.79 | 24.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 866.19 | 23.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 831.28 | 24.94 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 516.28 | 40.16 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.13 | 40.81 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 511.30 | 40.56 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.55 | 40.46 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 505.10 | 41.05 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.48 | 40.46 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.77 ms | 1 | 747.87 | 27.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.78 ms | 1 | 747.08 | 27.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.01 ms | 1 | 688.55 | 30.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 707.03 | 29.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.79 ms | 1 | 744.01 | 27.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.77 ms | 1 | 747.98 | 27.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 886.39 us | 0 | 2339.36 | 8.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 888.68 us | 0 | 2333.36 | 8.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 887.66 us | 0 | 2336.02 | 8.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.70 ms | 3 | 309.71 | 66.95 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.70 ms | 3 | 309.72 | 66.95 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.70 ms | 3 | 309.29 | 67.04 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.26 ms | 3 | 331.15 | 62.62 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.75 ms | 3 | 267.43 | 77.54 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.61 ms | 3 | 272.55 | 76.08 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.52 ms | 3 | 275.80 | 75.18 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.52 ms | 3 | 275.78 | 75.19 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.52 ms | 3 | 275.67 | 75.22 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.66 ms | 3 | 270.65 | 76.62 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 572.72 us | 0 | 3620.64 | 5.73 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 574.65 us | 0 | 3608.43 | 5.75 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 574.51 us | 0 | 3609.35 | 5.75 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 608.31 us | 0 | 3408.77 | 6.08 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1095.35 | 18.93 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.91 | 18.97 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1054.54 | 19.66 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1100.02 | 18.85 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.78 | 19.17 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.74 | 19.19 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 633.20 us | 0 | 3274.81 | 6.33 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 630.70 us | 0 | 3287.78 | 6.31 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 631.90 us | 0 | 3281.52 | 6.32 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 675.55 us | 0 | 3069.49 | 6.76 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1048.49 | 19.78 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1052.78 | 19.70 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1053.51 | 19.68 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1027.71 | 20.18 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1049.75 | 19.75 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1049.29 | 19.76 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 670.33 | 30.93 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 668.97 | 31.00 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.08 ms | 1 | 672.62 | 30.83 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.22 ms | 1 | 643.18 | 32.24 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 465.22 | 44.57 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 466.40 | 44.46 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 464.32 | 44.66 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 465.02 | 44.59 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 462.24 | 44.86 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 464.15 | 44.68 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.90 ms | 3 | 300.48 | 69.01 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.89 ms | 3 | 300.86 | 68.92 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.14 ms | 3 | 290.45 | 71.39 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.22 | 70.00 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.33 ms | 5 | 168.12 | 123.34 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.58 ms | 6 | 164.78 | 125.84 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.93 | 117.20 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.17 | 117.04 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.34 ms | 5 | 168.10 | 123.35 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 177.93 | 116.54 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 309.07 | 67.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.63 ms | 3 | 312.73 | 66.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.44 ms | 3 | 321.93 | 64.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 786.71 us | 0 | 2635.77 | 7.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 787.10 us | 0 | 2634.49 | 7.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 817.25 us | 0 | 2537.29 | 8.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 861.08 us | 0 | 2408.14 | 8.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.80 ms | 3 | 265.76 | 78.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.69 ms | 3 | 269.70 | 76.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.94 ms | 3 | 298.79 | 69.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.98 | 69.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.79 ms | 4 | 235.86 | 87.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.52 | 69.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 886.98 us | 0 | 2337.82 | 8.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 886.43 us | 0 | 2339.28 | 8.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 883.60 us | 0 | 2346.77 | 8.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.26 ms | 0 | 1647.53 | 12.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.26 ms | 0 | 1650.25 | 12.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.26 ms | 0 | 1646.94 | 12.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.15 | 18.73 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1102.88 | 18.80 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.19 | 18.73 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1103.43 | 18.79 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.63 | 18.86 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1101.27 | 18.83 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1108.01 | 18.71 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1110.86 | 18.67 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1104.21 | 18.78 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.24 | 18.86 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1104.10 | 18.78 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1102.45 | 18.81 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.80 | 19.10 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1102.11 | 18.81 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1075.36 | 19.28 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.65 | 19.01 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 997.73 | 20.78 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.81 | 19.08 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1101.54 | 18.82 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1100.23 | 18.85 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 16.91 ms | 8 | 122.63 | 169.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 16.67 ms | 8 | 124.42 | 166.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 16.90 ms | 8 | 122.69 | 169.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.01 ms | 1 | 516.53 | 40.14 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.01 ms | 1 | 516.85 | 40.12 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.03 ms | 1 | 514.76 | 40.28 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.09 ms | 1 | 506.75 | 40.92 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.31 | 40.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.05 ms | 1 | 512.39 | 40.47 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.04 ms | 1 | 513.50 | 40.38 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.01 ms | 1 | 516.60 | 40.14 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.36 ms | 3 | 281.70 | 73.61 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.38 ms | 3 | 280.88 | 73.83 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.41 ms | 3 | 279.85 | 74.10 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.42 ms | 3 | 279.45 | 74.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.32 ms | 3 | 283.09 | 73.25 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.41 ms | 3 | 279.70 | 74.14 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.33 | 73.44 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.44 ms | 3 | 278.69 | 74.40 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.42 ms | 3 | 279.30 | 74.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.40 ms | 3 | 280.15 | 74.02 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.38 ms | 3 | 281.12 | 73.76 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.51 ms | 3 | 275.94 | 75.15 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1183.90 | 17.52 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1217.42 | 17.03 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1154.22 | 17.97 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 387.87 us | 0 | 5346.18 | 3.88 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 726.39 | 28.55 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 705.23 | 29.40 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 699.52 | 29.64 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 717.38 | 28.91 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.88 ms | 1 | 719.35 | 28.83 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 711.58 | 29.14 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 593.04 us | 0 | 3496.53 | 5.93 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 618.12 us | 0 | 3354.68 | 6.18 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 584.03 us | 0 | 3550.51 | 5.84 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 749.18 us | 0 | 2767.82 | 7.49 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.40 | 19.19 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1023.52 | 20.26 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1056.11 | 19.63 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1013.87 | 20.45 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1073.56 | 19.32 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1062.99 | 19.51 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 866.48 | 23.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 860.97 | 24.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 861.78 | 24.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.52 ms | 1 | 821.66 | 25.24 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.13 | 40.81 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.49 | 40.86 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.06 | 40.81 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 512.85 | 40.43 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.14 | 40.41 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.60 | 40.45 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 12.11 ms | 5 | 171.18 | 121.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 12.09 ms | 5 | 171.46 | 120.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 12.13 ms | 5 | 170.99 | 121.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.48 ms | 6 | 166.18 | 124.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.68 ms | 4 | 238.81 | 86.83 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.62 ms | 4 | 240.68 | 86.15 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.73 ms | 4 | 237.54 | 87.30 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.59 ms | 4 | 241.38 | 85.91 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.66 ms | 4 | 239.41 | 86.61 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.79 ms | 4 | 235.78 | 87.95 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.24 ms | 3 | 286.21 | 72.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.31 ms | 3 | 283.82 | 73.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.57 ms | 3 | 273.76 | 75.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.58 ms | 3 | 273.48 | 75.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.44 ms | 3 | 278.54 | 74.44 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.49 ms | 3 | 276.98 | 74.86 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.36 ms | 3 | 281.57 | 73.64 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.38 ms | 3 | 281.02 | 73.79 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.41 ms | 3 | 279.66 | 74.15 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.61 ms | 3 | 272.47 | 76.10 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.71 ms | 3 | 268.80 | 77.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.85 ms | 3 | 264.10 | 78.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.65 ms | 3 | 270.96 | 76.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.68 ms | 3 | 269.87 | 76.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 298.04 | 69.58 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.07 ms | 3 | 293.39 | 70.68 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.67 | 70.13 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.24 | 69.53 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 294.95 | 70.30 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.17 | 70.01 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.89 ms | 4 | 233.32 | 88.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.94 ms | 4 | 232.06 | 89.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.84 ms | 4 | 234.62 | 88.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.88 ms | 4 | 233.57 | 88.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.83 ms | 4 | 234.79 | 88.32 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.78 ms | 4 | 236.20 | 87.79 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.64 ms | 4 | 240.14 | 86.35 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.69 ms | 4 | 238.60 | 86.91 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.69 ms | 4 | 238.63 | 86.89 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.69 ms | 4 | 238.51 | 86.94 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 11.92 ms | 5 | 174.02 | 119.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.22 | 118.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.80 | 117.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.80 ms | 5 | 175.75 | 117.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.36 ms | 5 | 167.72 | 123.63 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.40 ms | 5 | 167.19 | 124.02 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.38 ms | 5 | 167.56 | 123.75 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.36 ms | 5 | 167.70 | 123.65 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.54 ms | 6 | 165.40 | 125.37 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.63 ms | 6 | 164.16 | 126.32 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 851.96 | 24.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 859.53 | 24.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 858.84 | 24.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 831.42 | 24.94 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.05 | 40.42 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 504.39 | 41.11 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.71 | 41.00 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 512.69 | 40.45 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.13 ms | 1 | 502.04 | 41.30 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 511.41 | 40.55 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.04 ms | 4 | 229.42 | 90.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.00 ms | 4 | 230.41 | 90.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.04 ms | 4 | 229.48 | 90.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.77 ms | 1 | 748.51 | 27.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.76 ms | 1 | 751.70 | 27.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.81 ms | 1 | 737.38 | 28.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 886.31 us | 0 | 2339.58 | 8.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 884.21 us | 0 | 2345.14 | 8.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 883.28 us | 0 | 2347.61 | 8.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.76 ms | 3 | 306.85 | 67.58 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.19 ms | 3 | 288.43 | 71.89 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 308.94 | 67.12 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.25 ms | 3 | 332.01 | 62.46 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.58 ms | 3 | 273.50 | 75.82 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.53 ms | 3 | 275.48 | 75.27 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.59 ms | 3 | 273.16 | 75.91 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.57 ms | 3 | 273.78 | 75.74 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.01 | 75.40 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.50 ms | 3 | 276.59 | 74.97 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 583.46 us | 0 | 3553.98 | 5.83 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 584.20 us | 0 | 3549.49 | 5.84 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 595.38 us | 0 | 3482.79 | 5.95 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 646.46 us | 0 | 3207.62 | 6.46 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1071.78 | 19.35 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.16 ms | 1 | 961.16 | 21.57 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1074.86 | 19.29 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1060.97 | 19.54 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1066.75 | 19.44 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.11 | 19.82 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 676.59 us | 0 | 3064.77 | 6.77 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 705.56 us | 0 | 2938.93 | 7.06 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 658.59 us | 0 | 3148.53 | 6.59 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 742.09 us | 0 | 2794.27 | 7.42 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1028.85 | 20.15 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1030.21 | 20.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 ms | 0 | 1018.08 | 20.37 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.11 ms | 1 | 981.56 | 21.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.12 ms | 1 | 976.47 | 21.24 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1026.32 | 20.20 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.16 ms | 1 | 656.17 | 31.60 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.14 ms | 1 | 660.94 | 31.37 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.12 ms | 1 | 665.14 | 31.18 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.28 ms | 1 | 631.67 | 32.83 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 457.16 | 45.36 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.25 | 45.35 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 451.93 | 45.88 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.68 ms | 2 | 443.19 | 46.79 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.57 ms | 2 | 453.80 | 45.69 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.62 ms | 2 | 449.01 | 46.18 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.84 ms | 3 | 303.03 | 68.43 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.86 ms | 3 | 302.35 | 68.58 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.86 ms | 3 | 302.12 | 68.63 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.16 ms | 3 | 289.65 | 71.59 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.33 ms | 5 | 168.20 | 123.28 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.69 ms | 6 | 163.41 | 126.89 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.00 ms | 5 | 172.80 | 120.00 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.24 | 117.00 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.36 ms | 5 | 167.74 | 123.62 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.86 | 117.25 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 20.78 ms | 10 | 99.80 | 207.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 20.62 ms | 9 | 100.58 | 206.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 20.42 ms | 9 | 101.56 | 204.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 767.63 us | 0 | 2701.30 | 7.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 782.76 us | 0 | 2649.10 | 7.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 773.71 us | 0 | 2680.08 | 7.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 814.41 us | 0 | 2546.13 | 8.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.34 ms | 4 | 248.68 | 83.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.66 ms | 4 | 239.45 | 86.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.20 ms | 3 | 252.89 | 82.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.25 ms | 3 | 251.33 | 82.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.68 ms | 4 | 238.80 | 86.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.23 ms | 3 | 251.89 | 82.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 881.32 us | 0 | 2352.83 | 8.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 881.62 us | 0 | 2352.02 | 8.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 881.39 us | 0 | 2352.64 | 8.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.35 ms | 0 | 1540.51 | 13.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.41 ms | 0 | 1465.91 | 14.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1479.42 | 14.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1056.35 | 19.63 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.40 | 19.19 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.52 | 18.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.22 | 18.73 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1076.74 | 19.26 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1101.64 | 18.82 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1111.90 | 18.65 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.72 | 19.12 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1097.08 | 18.90 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1105.18 | 18.76 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1105.51 | 18.76 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1106.25 | 18.74 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1103.94 | 18.78 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1094.99 | 18.94 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1108.89 | 18.70 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.45 | 18.96 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1078.30 | 19.23 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1110.70 | 18.67 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1102.04 | 18.82 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1103.99 | 18.78 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 24.69 ms | 11 | 83.98 | 246.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 24.37 ms | 11 | 85.09 | 243.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 24.47 ms | 11 | 84.74 | 244.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.08 ms | 1 | 508.71 | 40.76 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.86 | 40.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.07 ms | 1 | 510.02 | 40.66 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.79 | 40.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.05 ms | 1 | 512.01 | 40.50 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.01 ms | 1 | 517.07 | 40.10 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.04 ms | 1 | 513.44 | 40.39 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.02 ms | 1 | 515.84 | 40.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.69 | 73.35 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.46 ms | 3 | 277.85 | 74.63 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.42 ms | 3 | 279.47 | 74.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.40 ms | 3 | 280.03 | 74.05 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.50 ms | 3 | 276.57 | 74.98 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.42 ms | 3 | 279.53 | 74.18 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.46 | 73.67 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.40 ms | 3 | 280.08 | 74.04 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.44 ms | 3 | 278.86 | 74.36 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.38 ms | 3 | 281.02 | 73.79 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.30 ms | 3 | 284.17 | 72.97 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.32 ms | 3 | 283.23 | 73.21 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1189.74 | 17.43 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1221.07 | 16.98 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1221.65 | 16.97 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 370.68 us | 0 | 5593.98 | 3.71 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 723.31 | 28.67 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 715.31 | 28.99 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 715.94 | 28.96 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 715.37 | 28.99 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 711.84 | 29.13 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 716.98 | 28.92 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 554.36 us | 0 | 3740.50 | 5.54 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 557.64 us | 0 | 3718.51 | 5.58 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 554.45 us | 0 | 3739.96 | 5.54 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 668.49 us | 0 | 3101.92 | 6.68 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.27 | 19.09 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.44 | 19.17 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1074.86 | 19.29 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1078.51 | 19.23 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1053.29 | 19.69 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1082.68 | 19.15 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 847.20 | 24.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 861.24 | 24.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 860.05 | 24.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.46 ms | 1 | 843.48 | 24.58 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.43 | 40.23 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.32 | 40.24 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 513.98 | 40.34 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.12 | 40.33 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.56 | 41.02 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.65 | 40.37 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 466.37 | 44.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 467.53 | 44.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.43 ms | 2 | 467.62 | 44.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 469.82 | 44.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.79 ms | 2 | 432.81 | 47.91 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.80 ms | 2 | 432.07 | 47.99 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.80 ms | 2 | 431.57 | 48.05 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.28 | 48.64 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.81 ms | 2 | 430.72 | 48.14 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 425.64 | 48.72 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.30 ms | 3 | 284.16 | 72.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.30 ms | 3 | 284.04 | 73.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.45 | 72.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.27 ms | 3 | 285.33 | 72.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.38 ms | 3 | 281.07 | 73.77 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.37 ms | 3 | 281.28 | 73.72 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.38 ms | 3 | 281.08 | 73.77 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.42 ms | 3 | 279.28 | 74.25 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.47 ms | 3 | 277.70 | 74.67 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.46 ms | 3 | 277.80 | 74.64 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.89 ms | 3 | 262.88 | 78.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.86 ms | 3 | 263.95 | 78.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.71 ms | 3 | 268.85 | 77.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.74 ms | 3 | 267.95 | 77.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 295.15 | 70.26 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 296.02 | 70.05 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.08 | 69.80 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.67 | 70.13 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.35 | 69.74 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.11 ms | 3 | 291.64 | 71.10 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.90 ms | 4 | 232.90 | 89.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.99 ms | 4 | 230.71 | 89.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.87 ms | 4 | 233.82 | 88.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.94 ms | 4 | 232.06 | 89.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.75 ms | 4 | 237.06 | 87.47 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.71 ms | 4 | 238.11 | 87.09 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.70 ms | 4 | 238.28 | 87.02 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.69 ms | 4 | 238.49 | 86.95 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.77 ms | 4 | 236.39 | 87.72 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.71 ms | 4 | 238.07 | 87.10 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.15 ms | 3 | 254.45 | 81.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.97 ms | 3 | 260.21 | 79.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.04 ms | 3 | 258.04 | 80.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.05 ms | 3 | 257.43 | 80.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.61 ms | 4 | 215.82 | 96.08 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.64 ms | 4 | 215.07 | 96.42 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.47 ms | 5 | 198.01 | 104.72 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.62 ms | 4 | 215.65 | 96.16 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.71 ms | 4 | 213.65 | 97.06 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.63 ms | 4 | 215.41 | 96.27 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 866.61 | 23.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 866.17 | 23.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 861.90 | 24.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.46 ms | 1 | 842.77 | 24.60 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.68 | 40.37 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 507.69 | 40.84 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.84 | 40.91 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.78 | 40.92 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.58 | 40.30 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 515.04 | 40.26 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.62 ms | 1 | 790.99 | 26.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 789.86 | 26.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 787.99 | 26.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 774.59 | 26.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.78 ms | 1 | 747.22 | 27.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.65 ms | 1 | 783.29 | 26.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 892.27 us | 0 | 2323.96 | 8.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 896.20 us | 0 | 2313.77 | 8.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 883.17 us | 0 | 2347.91 | 8.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.73 ms | 3 | 308.28 | 67.26 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.66 ms | 3 | 311.23 | 66.63 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.63 ms | 3 | 312.64 | 66.33 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.25 ms | 3 | 331.96 | 62.46 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.51 ms | 3 | 276.22 | 75.07 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.53 ms | 3 | 275.52 | 75.26 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.52 ms | 3 | 275.89 | 75.16 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.52 ms | 3 | 275.89 | 75.16 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.13 | 75.37 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.55 ms | 3 | 274.68 | 75.49 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 552.65 us | 0 | 3752.07 | 5.53 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 570.63 us | 0 | 3633.87 | 5.71 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 555.45 us | 0 | 3733.19 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 701.29 us | 0 | 2956.82 | 7.01 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1088.64 | 19.05 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.34 | 19.07 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1083.90 | 19.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.58 | 19.03 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.22 | 19.05 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.17 | 19.09 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 642.03 us | 0 | 3229.73 | 6.42 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 639.97 us | 0 | 3240.14 | 6.40 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 632.12 us | 0 | 3280.41 | 6.32 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 676.66 us | 0 | 3064.46 | 6.77 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1043.89 | 19.86 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1044.73 | 19.85 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1045.62 | 19.83 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1048.62 | 19.77 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1043.72 | 19.87 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1043.66 | 19.87 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 670.88 | 30.91 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 670.88 | 30.91 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 671.22 | 30.89 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.20 ms | 1 | 648.72 | 31.96 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.82 | 45.19 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.71 | 45.21 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.38 | 45.34 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.73 | 45.30 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.79 | 45.10 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.60 ms | 2 | 450.63 | 46.02 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.82 ms | 3 | 303.96 | 68.22 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.84 ms | 3 | 303.14 | 68.40 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.81 ms | 3 | 304.31 | 68.14 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 294.86 | 70.32 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.49 ms | 6 | 165.98 | 124.93 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.41 ms | 5 | 167.15 | 124.06 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.71 | 117.35 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.81 ms | 5 | 175.56 | 118.12 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.51 ms | 6 | 165.80 | 125.06 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.92 ms | 5 | 173.94 | 119.21 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1194.62 | 17.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.03 | 19.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1171.99 | 17.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 808.17 us | 0 | 2565.80 | 8.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 790.49 us | 0 | 2623.18 | 7.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 815.01 us | 0 | 2544.26 | 8.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 822.15 us | 0 | 2522.16 | 8.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.18 ms | 3 | 288.81 | 71.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.34 ms | 3 | 282.57 | 73.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.60 | 84.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.31 ms | 4 | 249.48 | 83.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.70 ms | 4 | 238.37 | 86.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.26 ms | 3 | 250.95 | 82.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 890.90 us | 0 | 2327.54 | 8.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 897.97 us | 0 | 2309.22 | 8.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 890.26 us | 0 | 2329.20 | 8.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1684.47 | 12.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.21 ms | 0 | 1707.73 | 12.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1722.37 | 12.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.98 | 18.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1110.09 | 18.68 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1110.24 | 18.68 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.21 | 18.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1116.95 | 18.56 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1114.27 | 18.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1108.49 | 18.71 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.60 | 18.91 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.35 | 18.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.48 | 18.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1116.31 | 18.58 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.85 ms | 0 | 1118.08 | 18.55 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.41 | 18.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.85 ms | 0 | 1117.99 | 18.55 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1115.80 | 18.58 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1053.77 | 19.68 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.97 | 18.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1105.92 | 18.75 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1109.79 | 18.68 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.54 | 18.86 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.33 ms | 1 | 623.19 | 33.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.18 ms | 1 | 651.50 | 31.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.25 ms | 1 | 637.34 | 32.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 516.13 | 40.18 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.37 | 40.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 516.06 | 40.18 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 516.10 | 40.18 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.03 ms | 1 | 514.99 | 40.27 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.52 | 40.22 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.02 ms | 1 | 515.28 | 40.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.03 ms | 1 | 514.38 | 40.31 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.35 ms | 3 | 282.20 | 73.48 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.41 ms | 3 | 279.96 | 74.07 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.41 ms | 3 | 279.82 | 74.10 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.44 ms | 3 | 278.90 | 74.35 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.32 ms | 3 | 283.42 | 73.16 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.44 ms | 3 | 278.55 | 74.44 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.42 ms | 3 | 279.36 | 74.23 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.44 ms | 3 | 278.60 | 74.43 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.41 ms | 3 | 279.85 | 74.10 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.40 ms | 3 | 280.33 | 73.97 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.45 ms | 3 | 278.19 | 74.54 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.51 ms | 3 | 276.25 | 75.06 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1215.02 | 17.07 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1219.21 | 17.01 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1213.55 | 17.09 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 382.69 us | 0 | 5418.44 | 3.83 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 730.29 | 28.39 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 730.98 | 28.37 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 714.85 | 29.01 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 715.88 | 28.97 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 717.14 | 28.91 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 726.88 | 28.53 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 555.75 us | 0 | 3731.21 | 5.56 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 559.84 us | 0 | 3703.92 | 5.60 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 554.70 us | 0 | 3738.25 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 601.60 us | 0 | 3446.83 | 6.02 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.95 | 19.18 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.13 | 19.06 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.99 | 19.09 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1072.95 | 19.33 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.31 | 19.12 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.68 | 19.21 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 863.41 | 24.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 862.96 | 24.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 860.44 | 24.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 830.42 | 24.97 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.47 | 40.23 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 511.96 | 40.50 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.71 | 40.37 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.10 | 40.33 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 511.82 | 40.51 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.43 | 40.95 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 466.57 | 44.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 467.10 | 44.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.43 ms | 2 | 468.18 | 44.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 471.92 | 43.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.40 | 48.63 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.95 | 48.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.21 | 48.20 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.27 | 48.42 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.33 | 48.52 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.06 | 48.44 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.48 ms | 3 | 277.28 | 74.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.30 ms | 3 | 284.04 | 73.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.31 ms | 3 | 283.57 | 73.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.02 ms | 3 | 258.44 | 80.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.45 ms | 3 | 278.41 | 74.48 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.41 ms | 3 | 279.97 | 74.06 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.55 ms | 3 | 274.80 | 75.46 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.38 ms | 3 | 280.88 | 73.82 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.69 ms | 3 | 269.48 | 76.95 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.70 ms | 3 | 269.16 | 77.04 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.78 ms | 3 | 266.42 | 77.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.71 ms | 3 | 268.84 | 77.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.69 ms | 3 | 269.79 | 76.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.71 ms | 3 | 268.97 | 77.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.70 | 70.36 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.78 | 69.64 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.45 | 70.18 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.93 | 69.60 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 296.90 | 69.84 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 294.10 | 70.51 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.97 ms | 4 | 231.12 | 89.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.96 ms | 4 | 231.50 | 89.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.88 ms | 4 | 233.38 | 88.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.86 ms | 4 | 234.09 | 88.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.65 ms | 4 | 239.65 | 86.52 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.66 ms | 4 | 239.52 | 86.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.67 ms | 4 | 239.08 | 86.73 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.66 ms | 4 | 239.41 | 86.61 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.87 ms | 4 | 233.72 | 88.72 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.76 ms | 4 | 236.68 | 87.61 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.20 ms | 3 | 253.00 | 81.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.08 ms | 3 | 256.72 | 80.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.32 ms | 4 | 249.36 | 83.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.23 ms | 3 | 252.00 | 82.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.09 ms | 4 | 205.58 | 100.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.01 ms | 4 | 207.11 | 100.12 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.94 ms | 4 | 208.71 | 99.35 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.94 ms | 4 | 208.64 | 99.39 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.93 ms | 4 | 208.82 | 99.30 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.94 ms | 4 | 208.67 | 99.37 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 847.47 | 24.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 865.56 | 23.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 864.15 | 24.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 836.06 | 24.80 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 513.90 | 40.35 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.21 | 40.33 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.89 | 40.59 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.77 | 40.36 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 510.00 | 40.66 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.81 | 40.91 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 789.88 | 26.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 789.37 | 26.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.62 ms | 1 | 790.66 | 26.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.67 ms | 1 | 776.87 | 26.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.67 ms | 1 | 776.23 | 26.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 778.23 | 26.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 913.48 us | 0 | 2270.01 | 9.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 915.27 us | 0 | 2265.56 | 9.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 882.43 us | 0 | 2349.88 | 8.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.94 ms | 3 | 298.77 | 69.40 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.34 ms | 3 | 282.47 | 73.41 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.75 ms | 3 | 307.33 | 67.47 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.26 ms | 3 | 331.29 | 62.59 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.51 ms | 3 | 276.10 | 75.10 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.52 ms | 3 | 275.77 | 75.19 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.02 | 75.40 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.58 ms | 3 | 273.54 | 75.81 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 274.86 | 75.44 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.58 ms | 3 | 273.48 | 75.82 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 553.46 us | 0 | 3746.62 | 5.53 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 571.12 us | 0 | 3630.74 | 5.71 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 553.60 us | 0 | 3745.70 | 5.54 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 604.76 us | 0 | 3428.80 | 6.05 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1076.44 | 19.26 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.17 | 19.04 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1083.90 | 19.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.18 | 19.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.75 | 18.98 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.74 | 19.01 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 634.31 us | 0 | 3269.08 | 6.34 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 656.41 us | 0 | 3158.99 | 6.56 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 630.36 us | 0 | 3289.55 | 6.30 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 696.13 us | 0 | 2978.74 | 6.96 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1045.92 | 19.83 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1045.74 | 19.83 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1042.59 | 19.89 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1036.05 | 20.01 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1044.85 | 19.85 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1009.02 | 20.55 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 669.83 | 30.96 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.11 ms | 1 | 666.89 | 31.09 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 670.73 | 30.92 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.18 ms | 1 | 652.43 | 31.78 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 451.97 | 45.88 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.75 ms | 2 | 436.94 | 47.46 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.66 ms | 2 | 444.81 | 46.62 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 459.16 | 45.16 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.68 ms | 2 | 443.16 | 46.79 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.68 ms | 2 | 443.05 | 46.80 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.81 ms | 3 | 304.30 | 68.14 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.82 ms | 3 | 304.05 | 68.20 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.82 ms | 3 | 304.21 | 68.16 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.71 | 69.65 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.75 ms | 6 | 162.65 | 127.49 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.34 ms | 5 | 168.08 | 123.37 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.87 ms | 5 | 174.69 | 118.70 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.72 | 116.68 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.40 ms | 5 | 167.20 | 124.02 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.82 ms | 5 | 175.46 | 118.18 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 463.15 | 44.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.61 ms | 2 | 449.71 | 46.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.41 | 45.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 775.40 us | 0 | 2674.23 | 7.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 791.53 us | 0 | 2619.73 | 7.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 774.72 us | 0 | 2676.59 | 7.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 806.54 us | 0 | 2570.97 | 8.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.65 ms | 4 | 239.67 | 86.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.65 ms | 4 | 239.69 | 86.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.23 ms | 3 | 251.89 | 82.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.27 ms | 3 | 250.88 | 82.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 243.97 | 84.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.82 ms | 3 | 265.09 | 78.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 882.32 us | 0 | 2350.16 | 8.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 895.41 us | 0 | 2315.80 | 8.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 881.54 us | 0 | 2352.26 | 8.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1003.42 | 20.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1003.54 | 20.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1003.80 | 20.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1114.75 | 18.60 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1116.67 | 18.57 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.96 | 18.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.03 | 18.66 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1115.27 | 18.59 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1110.26 | 18.68 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1102.27 | 18.81 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.09 | 18.63 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1114.83 | 18.60 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1105.22 | 18.76 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.79 | 18.65 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.77 | 18.63 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1109.74 | 18.69 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.22 | 18.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.08 | 18.63 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.69 | 18.98 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.80 | 18.72 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.87 | 18.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.19 | 18.66 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.29 | 18.63 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.19 ms | 1 | 650.48 | 31.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.19 ms | 1 | 650.39 | 31.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.19 ms | 1 | 649.50 | 31.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.09 ms | 1 | 507.47 | 40.86 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.03 ms | 1 | 514.43 | 40.31 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.08 ms | 1 | 508.16 | 40.81 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.03 ms | 1 | 514.85 | 40.28 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.06 ms | 1 | 510.17 | 40.65 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.31 | 40.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.13 ms | 1 | 502.60 | 41.26 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.10 ms | 1 | 506.15 | 40.97 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.46 ms | 3 | 277.91 | 74.62 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.58 ms | 3 | 273.44 | 75.83 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.60 ms | 3 | 272.75 | 76.02 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.42 ms | 3 | 279.46 | 74.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.45 ms | 3 | 278.34 | 74.50 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.45 ms | 3 | 278.42 | 74.48 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.54 ms | 3 | 275.08 | 75.38 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.39 ms | 3 | 280.78 | 73.85 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.44 ms | 3 | 278.67 | 74.41 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.46 ms | 3 | 277.96 | 74.60 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.35 | 73.70 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.42 ms | 3 | 279.40 | 74.22 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1216.05 | 17.05 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1214.54 | 17.07 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1194.18 | 17.36 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 370.40 us | 0 | 5598.23 | 3.70 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 724.32 | 28.63 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 725.67 | 28.57 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 726.26 | 28.55 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 727.97 | 28.48 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 728.13 | 28.48 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.88 ms | 1 | 718.86 | 28.85 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 557.41 us | 0 | 3720.08 | 5.57 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 571.59 us | 0 | 3627.80 | 5.72 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 557.93 us | 0 | 3716.62 | 5.58 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 649.53 us | 0 | 3192.47 | 6.50 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1056.75 | 19.62 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1057.51 | 19.61 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1061.47 | 19.54 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1066.07 | 19.45 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1061.76 | 19.53 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1037.25 | 19.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 850.20 | 24.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 841.03 | 24.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 866.56 | 23.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.46 ms | 1 | 842.38 | 24.62 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.12 ms | 1 | 503.81 | 41.16 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.02 | 40.50 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 498.60 | 41.59 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.47 | 40.78 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.49 | 40.46 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 512.73 | 40.44 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.42 ms | 2 | 468.64 | 44.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.42 ms | 2 | 469.21 | 44.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.43 ms | 2 | 468.28 | 44.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.49 | 45.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 424.65 | 48.83 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 423.92 | 48.92 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.12 | 49.01 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.40 | 48.97 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.98 ms | 2 | 416.10 | 49.83 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 423.95 | 48.91 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.33 ms | 3 | 282.81 | 73.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.27 ms | 3 | 285.20 | 72.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.28 ms | 3 | 284.64 | 72.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.18 | 73.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.48 ms | 3 | 277.26 | 74.79 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.44 ms | 3 | 278.70 | 74.40 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.41 ms | 3 | 279.74 | 74.12 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.58 ms | 3 | 273.45 | 75.83 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.47 ms | 3 | 277.64 | 74.69 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.47 ms | 3 | 277.42 | 74.75 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.76 ms | 3 | 267.16 | 77.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.89 ms | 3 | 262.90 | 78.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.67 ms | 3 | 270.41 | 76.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.68 ms | 3 | 270.01 | 76.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.56 | 69.92 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.74 | 69.64 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.08 ms | 3 | 292.76 | 70.83 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 294.80 | 70.34 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.75 | 69.88 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.69 | 70.13 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.88 ms | 4 | 233.48 | 88.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.89 ms | 4 | 233.37 | 88.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.87 ms | 4 | 233.69 | 88.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.89 ms | 4 | 233.24 | 88.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.67 ms | 4 | 239.06 | 86.74 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.71 ms | 4 | 237.99 | 87.13 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.65 ms | 4 | 239.71 | 86.50 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.66 ms | 4 | 239.46 | 86.59 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.75 ms | 4 | 236.98 | 87.50 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.79 ms | 4 | 235.88 | 87.91 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.10 ms | 3 | 256.10 | 80.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.96 ms | 3 | 260.37 | 79.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.99 ms | 3 | 259.62 | 79.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.98 ms | 3 | 259.78 | 79.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.64 ms | 4 | 215.14 | 96.39 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.60 ms | 4 | 216.02 | 95.99 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.65 ms | 4 | 214.80 | 96.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.67 ms | 4 | 214.45 | 96.69 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.67 ms | 4 | 214.36 | 96.73 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.62 ms | 4 | 215.44 | 96.25 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 863.82 | 24.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 866.83 | 23.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 863.50 | 24.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.46 ms | 1 | 843.21 | 24.59 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 511.54 | 40.54 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.32 | 40.87 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 498.49 | 41.60 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 511.83 | 40.51 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.96 | 40.66 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.83 | 40.59 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 786.00 | 26.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 789.42 | 26.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.65 ms | 1 | 783.54 | 26.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 773.36 | 26.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 774.94 | 26.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.69 ms | 1 | 771.44 | 26.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 886.06 us | 0 | 2340.26 | 8.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 888.67 us | 0 | 2333.37 | 8.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 887.47 us | 0 | 2336.53 | 8.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.73 ms | 3 | 308.18 | 67.29 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 309.02 | 67.10 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.77 ms | 3 | 306.47 | 67.66 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.24 ms | 3 | 332.14 | 62.43 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.53 ms | 3 | 275.56 | 75.25 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.52 ms | 3 | 275.88 | 75.16 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.55 ms | 3 | 274.72 | 75.48 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.57 ms | 3 | 274.08 | 75.66 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.76 ms | 3 | 267.35 | 77.56 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.53 ms | 3 | 275.36 | 75.30 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 557.68 us | 0 | 3718.25 | 5.58 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 555.72 us | 0 | 3731.36 | 5.56 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 555.23 us | 0 | 3734.68 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 610.54 us | 0 | 3396.34 | 6.11 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.49 | 19.03 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.56 | 19.21 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.62 | 19.01 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1075.95 | 19.27 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1082.01 | 19.16 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.15 | 19.06 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 631.86 us | 0 | 3281.72 | 6.32 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 631.10 us | 0 | 3285.70 | 6.31 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 631.67 us | 0 | 3282.73 | 6.32 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 679.97 us | 0 | 3049.54 | 6.80 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1043.25 | 19.88 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1047.89 | 19.79 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1021.18 | 20.31 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1044.40 | 19.85 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1043.82 | 19.87 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1045.41 | 19.84 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.16 ms | 1 | 656.79 | 31.57 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 671.30 | 30.89 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.12 ms | 1 | 665.12 | 31.18 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.18 ms | 1 | 652.05 | 31.80 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.51 | 45.03 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.43 | 44.65 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.91 | 44.60 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.62 | 44.73 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 462.17 | 44.87 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 460.28 | 45.05 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.88 ms | 3 | 301.28 | 68.83 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.39 | 68.35 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.63 | 68.29 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.35 | 69.74 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.33 ms | 5 | 168.18 | 123.30 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.33 ms | 5 | 168.21 | 123.27 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.36 | 116.92 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.23 | 117.00 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.38 ms | 5 | 167.52 | 123.78 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.92 | 117.20 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.43 | 48.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.68 ms | 2 | 442.68 | 46.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.72 ms | 2 | 439.67 | 47.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 874.53 us | 0 | 2371.09 | 8.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 821.39 us | 0 | 2524.50 | 8.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 800.83 us | 0 | 2589.32 | 8.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 863.66 us | 0 | 2400.93 | 8.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.47 ms | 3 | 277.46 | 74.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.64 ms | 4 | 239.90 | 86.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.24 ms | 3 | 251.53 | 82.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.27 ms | 3 | 250.71 | 82.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.63 ms | 4 | 240.35 | 86.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.24 ms | 3 | 251.68 | 82.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 888.99 us | 0 | 2332.55 | 8.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 917.67 us | 0 | 2259.64 | 9.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 886.11 us | 0 | 2340.13 | 8.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1683.77 | 12.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1734.54 | 11.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.22 ms | 0 | 1705.18 | 12.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1116.13 | 18.58 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1111.99 | 18.65 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.14 | 18.73 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1114.16 | 18.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1095.69 | 18.93 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.85 ms | 0 | 1118.00 | 18.55 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.41 | 18.98 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1117.58 | 18.55 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1106.84 | 18.73 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.85 ms | 0 | 1118.35 | 18.54 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.65 | 18.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.89 | 18.90 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1108.45 | 18.71 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1094.71 | 18.94 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1105.52 | 18.76 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1106.76 | 18.74 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1101.25 | 18.83 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1088.54 | 19.05 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1109.00 | 18.70 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.72 | 18.96 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.81 ms | 2 | 357.13 | 58.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 5.75 ms | 2 | 360.78 | 57.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 5.78 ms | 2 | 358.92 | 57.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.05 ms | 1 | 511.59 | 40.53 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.15 ms | 2 | 499.49 | 41.51 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.19 ms | 2 | 495.18 | 41.88 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.01 ms | 1 | 517.16 | 40.10 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.04 ms | 1 | 513.34 | 40.39 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.21 ms | 2 | 492.32 | 42.12 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.03 ms | 1 | 514.93 | 40.27 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.14 ms | 1 | 501.04 | 41.39 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.62 ms | 3 | 272.29 | 76.15 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.47 ms | 3 | 277.47 | 74.73 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.41 ms | 3 | 279.68 | 74.14 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.36 ms | 3 | 281.61 | 73.63 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.61 | 73.37 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.32 ms | 3 | 283.30 | 73.19 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.35 ms | 3 | 282.04 | 73.52 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.29 ms | 3 | 284.37 | 72.92 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.39 ms | 3 | 280.75 | 73.86 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.40 ms | 3 | 280.32 | 73.97 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.57 | 73.38 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 282.96 | 73.28 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1200.58 | 17.27 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1205.85 | 17.20 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1213.80 | 17.08 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 424.46 us | 0 | 4885.31 | 4.24 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 706.07 | 29.37 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 703.73 | 29.47 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 722.32 | 28.71 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 724.99 | 28.60 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 723.95 | 28.64 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 728.78 | 28.45 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 555.46 us | 0 | 3733.10 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 559.07 us | 0 | 3709.02 | 5.59 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 553.73 us | 0 | 3744.77 | 5.54 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 600.51 us | 0 | 3453.06 | 6.01 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.02 | 19.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1058.95 | 19.58 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.63 | 19.03 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1032.94 | 20.07 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.73 | 18.98 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.84 | 19.11 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 864.19 | 23.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 859.16 | 24.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 861.99 | 24.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 833.42 | 24.88 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.40 | 40.31 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.33 | 40.47 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.41 | 40.47 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.88 | 40.59 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 505.10 | 41.05 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.33 | 41.03 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.61 ms | 2 | 450.17 | 46.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.42 ms | 2 | 469.33 | 44.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.40 ms | 2 | 471.63 | 43.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 472.19 | 43.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.50 | 48.28 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 425.22 | 48.77 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.12 | 49.12 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.70 | 49.29 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.95 | 48.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 426.03 | 48.67 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.36 ms | 3 | 281.81 | 73.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.46 | 73.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.35 ms | 3 | 282.30 | 73.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.29 ms | 3 | 284.31 | 72.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.08 | 75.38 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.45 ms | 3 | 278.42 | 74.48 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.39 ms | 3 | 280.65 | 73.88 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.48 ms | 3 | 277.23 | 74.80 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.40 ms | 3 | 280.22 | 74.00 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.51 ms | 3 | 276.14 | 75.09 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.74 ms | 3 | 268.02 | 77.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.75 ms | 3 | 267.51 | 77.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.70 ms | 3 | 269.26 | 77.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.75 ms | 3 | 267.48 | 77.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.17 ms | 3 | 289.31 | 71.67 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 285.92 | 72.52 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 298.03 | 69.58 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.28 | 70.23 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.29 | 70.22 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 296.99 | 69.82 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.92 ms | 4 | 232.35 | 89.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.96 ms | 4 | 231.33 | 89.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.87 ms | 4 | 233.84 | 88.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.96 ms | 4 | 231.49 | 89.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.91 ms | 4 | 232.75 | 89.09 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.65 ms | 4 | 239.62 | 86.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.87 ms | 4 | 233.76 | 88.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.75 ms | 4 | 236.98 | 87.50 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.70 ms | 4 | 238.42 | 86.97 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.71 ms | 4 | 238.10 | 87.09 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.97 ms | 3 | 260.18 | 79.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.27 ms | 3 | 250.62 | 82.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.98 ms | 3 | 259.83 | 79.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.99 ms | 3 | 259.66 | 79.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.73 ms | 4 | 213.11 | 97.30 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.66 ms | 4 | 214.60 | 96.63 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.68 ms | 4 | 214.14 | 96.83 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.67 ms | 4 | 214.52 | 96.66 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.61 ms | 4 | 215.73 | 96.12 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.60 ms | 4 | 215.95 | 96.02 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 864.74 | 23.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 846.72 | 24.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 865.07 | 23.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 835.60 | 24.82 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 507.92 | 40.83 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.83 | 40.20 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 516.15 | 40.17 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.62 | 40.77 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 511.37 | 40.55 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 511.45 | 40.54 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 787.07 | 26.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 786.61 | 26.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 786.56 | 26.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 56.46 us | 0 | 36725.59 | 564.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 41.89 us | 0 | 49504.62 | 418.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 32.97 us | 0 | 62891.63 | 329.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 914.23 us | 0 | 2268.13 | 9.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 884.17 us | 0 | 2345.25 | 8.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 887.25 us | 0 | 2337.11 | 8.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.89 ms | 3 | 301.09 | 68.87 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.84 ms | 3 | 303.04 | 68.43 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.87 ms | 3 | 301.79 | 68.71 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.20 ms | 2 | 334.46 | 62.00 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.62 ms | 3 | 272.05 | 76.22 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.53 ms | 3 | 275.24 | 75.34 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.60 ms | 3 | 272.89 | 75.99 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.50 ms | 3 | 276.63 | 74.96 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.15 | 75.36 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.53 ms | 3 | 275.47 | 75.28 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 554.57 us | 0 | 3739.10 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 553.98 us | 0 | 3743.10 | 5.54 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 553.46 us | 0 | 3746.62 | 5.53 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 603.20 us | 0 | 3437.68 | 6.03 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1071.18 | 19.36 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1094.33 | 18.95 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.29 | 19.11 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.71 | 18.96 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.60 | 19.10 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.53 | 19.12 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 638.83 us | 0 | 3245.91 | 6.39 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 640.15 us | 0 | 3239.26 | 6.40 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 634.03 us | 0 | 3270.50 | 6.34 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 806.50 us | 0 | 2571.10 | 8.07 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1049.71 | 19.75 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1043.75 | 19.87 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1049.68 | 19.75 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1050.93 | 19.73 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1041.00 | 19.92 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1044.63 | 19.85 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.08 ms | 1 | 672.22 | 30.85 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.12 ms | 1 | 664.99 | 31.18 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 671.84 | 30.86 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.15 ms | 1 | 657.94 | 31.52 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.60 | 44.63 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.49 | 44.64 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.56 | 45.22 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.76 | 44.62 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.40 | 44.75 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.61 ms | 2 | 449.50 | 46.13 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.92 ms | 3 | 299.78 | 69.17 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.89 ms | 3 | 300.86 | 68.92 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.75 | 68.27 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.22 | 69.77 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.47 ms | 6 | 166.33 | 124.67 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.41 ms | 5 | 167.12 | 124.08 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.83 | 117.27 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.81 | 116.62 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.43 ms | 5 | 166.76 | 124.34 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.90 | 117.22 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 516.61 | 40.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.29 | 40.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.87 | 40.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 829.44 us | 0 | 2499.99 | 8.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 781.28 us | 0 | 2654.11 | 7.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 808.81 us | 0 | 2563.77 | 8.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 882.33 us | 0 | 2350.14 | 8.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.13 ms | 3 | 254.93 | 81.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.64 ms | 4 | 239.95 | 86.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.25 ms | 3 | 251.21 | 82.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.27 ms | 3 | 250.84 | 82.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.69 ms | 4 | 238.51 | 86.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.23 ms | 3 | 286.87 | 72.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 877.18 us | 0 | 2363.95 | 8.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 915.26 us | 0 | 2265.58 | 9.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 884.45 us | 0 | 2344.52 | 8.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.21 ms | 0 | 1715.44 | 12.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.19 ms | 0 | 1746.18 | 11.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1726.67 | 12.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.49 | 18.66 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1098.12 | 18.88 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.39 | 18.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.43 | 18.86 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1071.97 | 19.34 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1044.72 | 19.85 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1115.84 | 18.58 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1116.21 | 18.58 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.30 | 18.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.36 | 18.66 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.72 | 19.01 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.02 | 18.63 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.88 | 18.90 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1111.95 | 18.65 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.81 | 18.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1101.03 | 18.83 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.22 | 18.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.66 | 18.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.71 | 18.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.61 | 18.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.19 ms | 1 | 650.63 | 31.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.22 ms | 1 | 643.71 | 32.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.19 ms | 1 | 649.83 | 31.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.07 ms | 1 | 509.04 | 40.74 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.07 ms | 1 | 509.08 | 40.73 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.05 ms | 1 | 512.38 | 40.47 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.06 ms | 1 | 510.72 | 40.60 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.12 ms | 1 | 503.61 | 41.17 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.14 ms | 1 | 500.47 | 41.43 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.01 ms | 1 | 516.98 | 40.11 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.03 ms | 1 | 515.15 | 40.25 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.48 | 73.41 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.33 | 73.44 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.36 ms | 3 | 281.57 | 73.64 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.41 ms | 3 | 279.97 | 74.07 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.41 | 73.69 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.43 ms | 3 | 279.07 | 74.30 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.60 | 73.38 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.40 ms | 3 | 280.16 | 74.01 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.18 | 73.75 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.39 ms | 3 | 280.66 | 73.88 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.30 ms | 3 | 284.24 | 72.95 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.36 ms | 3 | 281.67 | 73.62 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1223.07 | 16.95 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1206.04 | 17.19 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1220.80 | 16.99 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 386.77 us | 0 | 5361.26 | 3.87 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.92 ms | 1 | 710.98 | 29.17 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 713.55 | 29.06 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.92 ms | 1 | 710.53 | 29.18 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 711.70 | 29.14 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 715.43 | 28.98 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 716.23 | 28.95 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 572.11 us | 0 | 3624.46 | 5.72 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 610.49 us | 0 | 3396.62 | 6.10 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 572.49 us | 0 | 3622.07 | 5.72 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 630.90 us | 0 | 3286.73 | 6.31 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1033.36 | 20.07 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1039.55 | 19.95 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 ms | 0 | 1015.81 | 20.41 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1061.64 | 19.53 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1056.16 | 19.63 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1055.31 | 19.65 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 865.54 | 23.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 863.63 | 24.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 866.49 | 23.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.59 ms | 1 | 801.49 | 25.87 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.94 | 40.90 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.14 ms | 1 | 500.93 | 41.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 507.94 | 40.82 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.13 ms | 1 | 501.79 | 41.32 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.25 | 40.88 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.01 | 40.74 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 466.91 | 44.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 465.85 | 44.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.42 ms | 2 | 469.55 | 44.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.37 ms | 2 | 474.61 | 43.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.81 ms | 2 | 431.20 | 48.09 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.81 ms | 2 | 430.69 | 48.15 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.80 ms | 2 | 431.96 | 48.00 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.80 ms | 2 | 432.39 | 47.96 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.21 | 48.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.63 | 48.15 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.27 ms | 3 | 285.15 | 72.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.34 ms | 3 | 282.46 | 73.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.15 | 72.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.18 | 72.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.45 ms | 3 | 278.18 | 74.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.51 ms | 3 | 276.14 | 75.09 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.46 ms | 3 | 277.82 | 74.64 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.43 ms | 3 | 279.21 | 74.27 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.47 ms | 3 | 277.43 | 74.74 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.45 ms | 3 | 278.40 | 74.48 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.73 ms | 3 | 268.31 | 77.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.68 ms | 3 | 270.03 | 76.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.73 ms | 3 | 268.39 | 77.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.76 ms | 3 | 267.17 | 77.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.03 | 69.81 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.86 | 69.85 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.66 | 69.90 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.61 | 69.91 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.12 | 70.03 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.07 ms | 3 | 293.11 | 70.75 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.00 ms | 4 | 230.45 | 89.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.20 ms | 4 | 225.50 | 91.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.16 ms | 4 | 226.29 | 91.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.92 ms | 4 | 232.58 | 89.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.69 ms | 4 | 238.67 | 86.88 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.67 ms | 4 | 239.22 | 86.68 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.70 ms | 4 | 238.21 | 87.05 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.67 ms | 4 | 239.25 | 86.67 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.67 ms | 4 | 239.22 | 86.68 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.74 ms | 4 | 237.35 | 87.36 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 243.85 | 85.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.67 | 84.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.53 ms | 4 | 243.18 | 85.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.31 ms | 4 | 249.66 | 83.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.81 ms | 4 | 211.38 | 98.10 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.86 ms | 4 | 210.27 | 98.62 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.92 ms | 4 | 209.11 | 99.16 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.85 ms | 4 | 210.48 | 98.52 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.82 ms | 4 | 211.06 | 98.25 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.80 ms | 4 | 211.56 | 98.01 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 864.34 | 23.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 861.57 | 24.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 863.34 | 24.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 833.45 | 24.88 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.31 | 40.40 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.34 | 40.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.33 | 40.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 506.12 | 40.97 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.20 | 40.88 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.14 | 40.89 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.72 ms | 1 | 761.50 | 27.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 789.24 | 26.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 778.87 | 26.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.75 ms | 1 | 754.64 | 27.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.71 ms | 1 | 764.52 | 27.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 786.25 | 26.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 882.88 us | 0 | 2348.68 | 8.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 882.12 us | 0 | 2350.70 | 8.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 881.38 us | 0 | 2352.66 | 8.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.64 ms | 3 | 312.48 | 66.36 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.78 ms | 3 | 305.97 | 67.77 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.64 ms | 3 | 312.51 | 66.35 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.27 ms | 3 | 330.94 | 62.66 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.55 ms | 3 | 274.68 | 75.49 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.60 ms | 3 | 272.88 | 75.99 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.52 ms | 3 | 275.65 | 75.23 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.16 | 75.36 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.73 ms | 3 | 268.37 | 77.27 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.79 ms | 3 | 266.24 | 77.88 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 565.86 us | 0 | 3664.50 | 5.66 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 575.97 us | 0 | 3600.17 | 5.76 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 552.22 us | 0 | 3755.04 | 5.52 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 607.95 us | 0 | 3410.81 | 6.08 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1026.09 | 20.21 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.73 | 19.08 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.22 | 19.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.96 | 19.02 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.05 | 19.08 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.49 | 19.12 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 640.83 us | 0 | 3235.82 | 6.41 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 637.09 us | 0 | 3254.79 | 6.37 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 626.45 us | 0 | 3310.07 | 6.26 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 677.40 us | 0 | 3061.11 | 6.77 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 ms | 0 | 1014.76 | 20.43 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1010.00 | 20.53 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 ms | 0 | 1015.05 | 20.43 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1020.04 | 20.33 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1029.89 | 20.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1033.28 | 20.07 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 669.53 | 30.97 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.17 ms | 1 | 654.30 | 31.69 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.18 ms | 1 | 652.36 | 31.79 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.34 ms | 1 | 620.62 | 33.41 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.77 | 45.00 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.34 | 45.24 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.58 | 45.12 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.89 | 44.99 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.78 | 45.00 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 461.06 | 44.97 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.87 ms | 3 | 301.91 | 68.68 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.86 ms | 3 | 302.37 | 68.58 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.86 ms | 3 | 302.28 | 68.60 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.31 | 70.22 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.32 ms | 5 | 168.30 | 123.21 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.42 ms | 5 | 167.02 | 124.15 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.15 ms | 5 | 170.71 | 121.47 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.93 ms | 5 | 173.88 | 119.25 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.37 ms | 5 | 167.64 | 123.69 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.85 | 116.59 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.34 | 49.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.45 | 50.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.21 | 49.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 786.57 us | 0 | 2636.25 | 7.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 808.65 us | 0 | 2564.27 | 8.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 811.37 us | 0 | 2555.66 | 8.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 802.69 us | 0 | 2583.32 | 8.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.12 ms | 3 | 291.24 | 71.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.63 ms | 3 | 271.72 | 76.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.99 ms | 3 | 259.62 | 79.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.98 ms | 3 | 259.72 | 79.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.57 ms | 3 | 273.77 | 75.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.25 ms | 3 | 251.48 | 82.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 910.46 us | 0 | 2277.54 | 9.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 885.10 us | 0 | 2342.80 | 8.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 901.11 us | 0 | 2301.16 | 9.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.49 ms | 0 | 1390.78 | 14.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.48 ms | 0 | 1402.51 | 14.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1451.02 | 14.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1117.04 | 18.56 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.63 | 18.86 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.85 ms | 0 | 1117.96 | 18.55 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1106.71 | 18.74 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.78 | 19.06 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.54 | 19.19 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.72 | 18.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1071.13 | 19.36 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1088.53 | 19.05 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1078.93 | 19.22 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.17 | 18.97 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1100.83 | 18.84 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.06 | 18.66 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.81 | 19.17 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.44 | 19.07 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1076.54 | 19.26 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1073.43 | 19.32 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.85 | 18.85 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1071.98 | 19.34 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1074.50 | 19.30 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.95 | 39.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.16 | 39.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.20 | 39.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
