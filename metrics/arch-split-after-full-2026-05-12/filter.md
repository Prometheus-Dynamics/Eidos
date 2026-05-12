# Eidos filter Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.17 ms | 2 | 497.66 | 41.67 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.16 ms | 2 | 498.85 | 41.57 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.10 ms | 1 | 505.41 | 41.03 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.03 ms | 1 | 515.01 | 40.26 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.13 ms | 1 | 502.30 | 41.28 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.11 ms | 1 | 504.73 | 41.08 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.25 ms | 2 | 487.98 | 42.49 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.14 ms | 1 | 500.67 | 41.42 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.68 ms | 3 | 270.02 | 76.80 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.62 ms | 3 | 272.18 | 76.19 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.74 ms | 3 | 267.79 | 77.43 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.59 ms | 3 | 273.22 | 75.89 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.27 ms | 3 | 285.29 | 72.68 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.32 ms | 3 | 283.13 | 73.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.29 ms | 3 | 284.53 | 72.88 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.32 ms | 3 | 283.17 | 73.23 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.63 ms | 3 | 271.64 | 76.34 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.53 ms | 3 | 275.20 | 75.35 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.56 ms | 3 | 274.27 | 75.61 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.50 ms | 3 | 276.41 | 75.02 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.79 ms | 0 | 1159.20 | 17.89 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1180.70 | 17.56 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1196.71 | 17.33 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 404.81 us | 0 | 5122.37 | 4.05 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 727.49 | 28.50 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 727.01 | 28.52 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 724.24 | 28.63 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 729.29 | 28.43 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 729.69 | 28.42 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 728.12 | 28.48 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 565.78 us | 0 | 3665.04 | 5.66 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 569.82 us | 0 | 3639.02 | 5.70 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 550.02 us | 0 | 3770.01 | 5.50 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 627.40 us | 0 | 3305.07 | 6.27 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1100.82 | 18.84 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1067.44 | 19.43 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.65 | 18.91 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.83 | 19.01 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1042.30 | 19.89 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1095.88 | 18.92 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 884.88 | 23.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.98 | 23.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 873.96 | 23.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 829.38 | 25.00 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.14 ms | 1 | 500.99 | 41.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.83 | 40.67 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.42 | 40.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 510.10 | 40.65 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.85 | 40.99 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.40 | 40.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.66 ms | 2 | 445.11 | 46.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.71 ms | 2 | 440.16 | 47.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.63 ms | 2 | 447.80 | 46.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.80 ms | 2 | 431.82 | 48.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.09 ms | 2 | 407.62 | 50.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.24 ms | 2 | 395.53 | 52.43 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.13 ms | 2 | 404.01 | 51.33 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.13 ms | 2 | 403.95 | 51.33 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.11 ms | 2 | 405.60 | 51.12 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.07 ms | 2 | 409.26 | 50.67 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.12 | 73.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.24 ms | 3 | 286.31 | 72.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.30 ms | 3 | 284.18 | 72.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.81 | 72.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.34 ms | 3 | 282.69 | 73.35 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.43 ms | 3 | 279.20 | 74.27 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.27 ms | 3 | 285.22 | 72.70 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 285.82 | 72.55 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.27 ms | 3 | 285.18 | 72.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.36 ms | 3 | 281.79 | 73.59 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.90 ms | 3 | 262.63 | 78.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.87 ms | 3 | 263.54 | 78.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.09 ms | 3 | 256.17 | 80.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.86 ms | 3 | 263.97 | 78.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.22 ms | 3 | 287.04 | 72.24 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.31 ms | 3 | 283.49 | 73.15 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.24 ms | 3 | 286.47 | 72.39 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 285.95 | 72.52 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.41 ms | 3 | 279.83 | 74.10 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.59 ms | 3 | 273.09 | 75.93 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.89 ms | 4 | 233.23 | 88.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.17 ms | 4 | 226.05 | 91.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.96 ms | 4 | 231.32 | 89.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.05 ms | 4 | 229.08 | 90.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.03 ms | 4 | 229.57 | 90.33 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.96 ms | 4 | 231.44 | 89.59 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.93 ms | 4 | 232.29 | 89.27 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.71 ms | 4 | 237.99 | 87.13 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.74 ms | 4 | 237.12 | 87.45 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.70 ms | 4 | 238.34 | 87.00 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 11.28 ms | 5 | 183.76 | 112.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.45 ms | 4 | 219.32 | 94.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.61 ms | 4 | 215.78 | 96.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.34 ms | 4 | 221.91 | 93.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.92 ms | 5 | 189.91 | 109.19 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.97 ms | 5 | 189.00 | 109.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.98 ms | 5 | 188.92 | 109.76 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.98 ms | 5 | 188.92 | 109.76 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.11 ms | 5 | 186.70 | 111.07 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.91 ms | 5 | 174.08 | 119.12 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 884.43 | 23.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.46 ms | 1 | 841.84 | 24.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 881.65 | 23.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 844.92 | 24.54 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.35 | 40.47 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.49 | 39.76 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.13 | 39.79 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 516.88 | 40.12 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 520.35 | 39.85 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 510.01 | 40.66 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.88 ms | 1 | 720.60 | 28.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 733.21 | 28.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.88 ms | 1 | 719.04 | 28.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 728.64 | 28.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.75 ms | 1 | 754.03 | 27.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.82 ms | 1 | 734.58 | 28.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 602.74 us | 0 | 3440.27 | 6.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 600.28 us | 0 | 3454.39 | 6.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 602.61 us | 0 | 3441.06 | 6.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.81 ms | 3 | 304.58 | 68.08 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.10 ms | 3 | 292.00 | 71.01 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.85 ms | 3 | 302.66 | 68.51 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.43 ms | 3 | 322.34 | 64.33 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.68 ms | 3 | 270.12 | 76.77 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.87 ms | 3 | 263.57 | 78.67 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.62 ms | 3 | 272.21 | 76.18 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.53 ms | 3 | 275.51 | 75.26 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.61 ms | 3 | 272.51 | 76.09 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.68 ms | 3 | 269.92 | 76.82 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 550.61 us | 0 | 3766.03 | 5.51 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 552.80 us | 0 | 3751.11 | 5.53 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 569.20 us | 0 | 3642.99 | 5.69 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 617.13 us | 0 | 3360.09 | 6.17 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1058.55 | 19.59 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1059.31 | 19.57 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1082.41 | 19.16 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.23 | 18.92 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1053.15 | 19.69 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1033.53 | 20.06 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 640.03 us | 0 | 3239.83 | 6.40 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 633.47 us | 0 | 3273.39 | 6.33 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 667.26 us | 0 | 3107.63 | 6.67 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 732.73 us | 0 | 2829.95 | 7.33 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1045.81 | 19.83 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.14 ms | 1 | 966.79 | 21.45 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 ms | 0 | 1016.36 | 20.40 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1040.10 | 19.94 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1002.14 | 20.69 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1031.11 | 20.11 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.15 ms | 1 | 659.19 | 31.46 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.16 ms | 1 | 656.06 | 31.61 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.11 ms | 1 | 666.78 | 31.10 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.35 ms | 1 | 618.17 | 33.54 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 465.80 | 44.52 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 465.00 | 44.59 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 465.20 | 44.57 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 462.21 | 44.86 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.86 | 45.19 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.82 | 44.71 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.89 ms | 3 | 301.13 | 68.86 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.81 ms | 3 | 304.36 | 68.13 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.84 ms | 3 | 303.37 | 68.35 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.99 | 69.59 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.09 ms | 5 | 171.49 | 120.91 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.05 ms | 5 | 172.02 | 120.54 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.84 | 117.26 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.70 | 117.35 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.97 ms | 5 | 173.27 | 119.67 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.12 | 117.07 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.75 ms | 3 | 307.01 | 67.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 308.80 | 67.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.37 ms | 3 | 325.46 | 63.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 814.63 us | 0 | 2545.46 | 8.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 780.50 us | 0 | 2656.77 | 7.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 792.68 us | 0 | 2615.94 | 7.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 805.98 us | 0 | 2572.77 | 8.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.94 ms | 3 | 298.93 | 69.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.71 ms | 4 | 238.08 | 87.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.81 ms | 3 | 265.37 | 78.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.45 ms | 3 | 278.50 | 74.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.72 ms | 4 | 237.72 | 87.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.93 ms | 3 | 261.61 | 79.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 601.42 us | 0 | 3447.81 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 626.33 us | 0 | 3310.69 | 6.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 601.20 us | 0 | 3449.12 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.50 ms | 0 | 1382.37 | 15.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.51 ms | 0 | 1377.56 | 15.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.50 ms | 0 | 1385.44 | 14.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.16 | 19.06 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1097.42 | 18.90 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1103.90 | 18.78 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1095.75 | 18.92 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.12 | 18.97 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.36 | 18.66 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.17 | 19.13 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.82 | 18.63 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1102.73 | 18.80 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1103.41 | 18.79 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1066.54 | 19.44 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1098.85 | 18.87 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1069.81 | 19.38 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.28 | 19.12 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1067.20 | 19.43 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.36 | 18.86 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1075.46 | 19.28 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.48 | 18.86 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.33 | 19.21 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1063.45 | 19.50 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 17.00 ms | 8 | 122.01 | 169.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 17.10 ms | 8 | 121.27 | 170.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 17.56 ms | 8 | 118.09 | 175.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.03 ms | 1 | 514.16 | 40.33 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.13 ms | 1 | 502.27 | 41.28 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.85 | 40.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.12 ms | 1 | 503.54 | 41.18 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.01 ms | 1 | 517.34 | 40.08 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.04 ms | 1 | 513.87 | 40.35 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.01 ms | 1 | 517.25 | 40.09 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.10 ms | 1 | 505.46 | 41.02 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.61 ms | 3 | 272.33 | 76.14 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.54 ms | 3 | 274.93 | 75.42 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.62 ms | 3 | 272.21 | 76.18 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.70 ms | 3 | 269.28 | 77.00 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.44 ms | 3 | 278.58 | 74.43 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.58 ms | 3 | 273.73 | 75.75 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.49 ms | 3 | 276.96 | 74.87 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.57 ms | 3 | 274.08 | 75.66 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.81 ms | 3 | 265.40 | 78.13 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.70 ms | 3 | 269.21 | 77.03 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.49 ms | 3 | 276.81 | 74.91 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.55 ms | 3 | 274.50 | 75.54 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1220.31 | 16.99 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1214.82 | 17.07 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1218.75 | 17.01 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 383.45 us | 0 | 5407.69 | 3.83 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 723.41 | 28.66 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 728.34 | 28.47 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 725.47 | 28.58 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 727.41 | 28.51 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 718.49 | 28.86 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 727.60 | 28.50 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 597.86 us | 0 | 3468.39 | 5.98 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 580.68 us | 0 | 3570.99 | 5.81 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 577.96 us | 0 | 3587.81 | 5.78 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 647.34 us | 0 | 3203.29 | 6.47 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1053.39 | 19.68 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1059.88 | 19.56 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1076.92 | 19.25 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1042.24 | 19.90 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1077.65 | 19.24 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1078.60 | 19.23 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 875.89 | 23.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.42 ms | 1 | 856.38 | 24.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 887.98 | 23.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 845.25 | 24.53 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.14 ms | 1 | 500.27 | 41.45 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.56 | 40.22 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 517.56 | 40.06 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.93 | 40.66 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.32 | 40.24 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.07 | 40.03 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 12.27 ms | 5 | 168.98 | 122.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 12.32 ms | 5 | 168.35 | 123.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 12.37 ms | 5 | 167.69 | 123.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.32 ms | 5 | 168.28 | 123.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.63 ms | 4 | 240.27 | 86.30 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.65 ms | 4 | 239.59 | 86.55 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.65 ms | 4 | 239.78 | 86.48 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.52 ms | 4 | 243.27 | 85.24 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.62 ms | 4 | 240.49 | 86.22 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.55 ms | 4 | 242.42 | 85.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.42 ms | 3 | 279.33 | 74.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.43 ms | 3 | 279.18 | 74.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.45 ms | 3 | 278.39 | 74.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.40 ms | 3 | 280.37 | 73.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.21 ms | 3 | 287.60 | 72.10 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.57 | 69.68 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 296.96 | 69.83 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.23 ms | 3 | 286.99 | 72.25 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.84 | 70.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.07 ms | 3 | 293.42 | 70.67 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.10 ms | 3 | 255.97 | 81.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.99 ms | 3 | 259.45 | 79.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.00 ms | 3 | 259.22 | 79.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.02 ms | 3 | 258.53 | 80.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.57 | 70.16 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.09 ms | 3 | 292.59 | 70.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.24 ms | 3 | 286.33 | 72.42 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.60 | 70.15 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 293.93 | 70.55 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.51 | 70.41 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.00 ms | 4 | 230.33 | 90.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.04 ms | 4 | 229.49 | 90.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.88 ms | 4 | 233.55 | 88.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.01 ms | 4 | 230.15 | 90.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.75 ms | 4 | 236.87 | 87.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.79 ms | 4 | 235.96 | 87.88 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.86 ms | 4 | 234.02 | 88.61 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.86 ms | 4 | 234.04 | 88.60 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.70 ms | 4 | 238.34 | 87.00 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.69 ms | 4 | 238.72 | 86.86 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 11.95 ms | 5 | 173.51 | 119.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 11.90 ms | 5 | 174.21 | 119.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.24 | 118.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.97 ms | 5 | 173.24 | 119.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.46 ms | 6 | 166.47 | 124.56 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.60 ms | 6 | 164.55 | 126.01 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.46 ms | 6 | 166.46 | 124.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.48 ms | 6 | 166.09 | 124.85 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.65 ms | 6 | 163.88 | 126.53 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.56 ms | 6 | 165.14 | 125.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.36 ms | 1 | 879.58 | 23.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 883.05 | 23.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.36 ms | 1 | 877.59 | 23.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 848.68 | 24.43 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.14 ms | 1 | 500.45 | 41.44 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.68 | 39.60 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 521.93 | 39.73 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.81 | 39.66 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.28 | 39.70 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.19 | 40.41 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.04 ms | 4 | 229.33 | 90.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.16 ms | 4 | 226.43 | 91.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.19 ms | 4 | 225.63 | 91.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.75 ms | 1 | 754.15 | 27.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.99 ms | 1 | 693.60 | 29.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 704.12 | 29.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 632.47 us | 0 | 3278.57 | 6.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 614.37 us | 0 | 3375.15 | 6.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 606.96 us | 0 | 3416.39 | 6.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.79 ms | 3 | 305.41 | 67.89 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.81 ms | 3 | 304.48 | 68.10 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.91 ms | 3 | 300.27 | 69.06 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.27 ms | 3 | 330.49 | 62.74 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.18 | 75.36 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.66 ms | 3 | 270.66 | 76.61 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.53 ms | 3 | 275.32 | 75.32 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.05 | 75.39 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.73 ms | 3 | 268.14 | 77.33 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.67 ms | 3 | 270.45 | 76.67 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 574.14 us | 0 | 3611.64 | 5.74 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 574.67 us | 0 | 3608.31 | 5.75 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 579.21 us | 0 | 3580.04 | 5.79 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 686.90 us | 0 | 3018.76 | 6.87 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1038.40 | 19.97 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1068.00 | 19.42 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1045.31 | 19.84 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1068.81 | 19.40 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.12 | 19.22 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1074.41 | 19.30 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 688.15 us | 0 | 3013.30 | 6.88 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 693.76 us | 0 | 2988.93 | 6.94 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 672.83 us | 0 | 3081.93 | 6.73 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 790.06 us | 0 | 2624.62 | 7.90 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1024.66 | 20.24 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1019.21 | 20.35 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1007.86 | 20.57 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 998.77 | 20.76 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1024.28 | 20.24 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1011.93 | 20.49 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.13 ms | 1 | 661.52 | 31.35 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 670.36 | 30.93 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.11 ms | 1 | 665.86 | 31.14 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.22 ms | 1 | 644.13 | 32.19 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.60 ms | 2 | 451.08 | 45.97 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 458.20 | 45.26 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 464.31 | 44.66 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.46 | 45.13 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.65 ms | 2 | 446.03 | 46.49 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.34 | 45.44 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.73 | 70.36 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.69 | 68.28 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.89 ms | 3 | 300.75 | 68.95 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.89 | 70.56 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.02 ms | 5 | 172.46 | 120.24 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.10 ms | 5 | 171.32 | 121.04 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.78 ms | 5 | 175.96 | 117.84 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 178.04 | 116.47 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.95 ms | 5 | 173.46 | 119.54 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.80 ms | 5 | 175.74 | 117.99 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 20.44 ms | 9 | 101.47 | 204.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 20.51 ms | 9 | 101.09 | 205.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 20.30 ms | 9 | 102.14 | 203.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 774.09 us | 0 | 2678.77 | 7.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 800.73 us | 0 | 2589.65 | 8.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 776.62 us | 0 | 2670.04 | 7.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 828.02 us | 0 | 2504.28 | 8.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.59 ms | 4 | 241.26 | 85.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.75 ms | 4 | 237.11 | 87.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.90 ms | 3 | 262.37 | 79.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.86 ms | 3 | 263.85 | 78.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.01 ms | 3 | 258.84 | 80.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 274.92 | 75.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 616.33 us | 0 | 3364.42 | 6.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 635.50 us | 0 | 3262.93 | 6.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 609.65 us | 0 | 3401.30 | 6.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1318.89 | 15.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.50 ms | 0 | 1382.58 | 15.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.55 ms | 0 | 1338.45 | 15.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1106.99 | 18.73 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.29 | 18.98 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.26 | 18.73 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.66 | 18.72 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1058.19 | 19.60 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1102.32 | 18.81 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1111.90 | 18.65 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.89 | 19.08 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1070.45 | 19.37 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1109.71 | 18.69 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1097.81 | 18.89 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.15 | 19.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.41 | 18.72 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1069.82 | 19.38 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.19 | 18.97 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.60 | 18.72 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1108.79 | 18.70 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.67 | 19.08 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1106.56 | 18.74 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1105.97 | 18.75 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 24.96 ms | 12 | 83.07 | 249.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 24.59 ms | 11 | 84.31 | 245.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 25.00 ms | 12 | 82.93 | 250.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 516.17 | 40.17 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.09 ms | 1 | 506.41 | 40.95 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 516.34 | 40.16 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.01 ms | 1 | 516.74 | 40.13 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.05 ms | 1 | 512.26 | 40.48 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.17 ms | 2 | 497.35 | 41.69 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.06 ms | 1 | 510.88 | 40.59 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.13 ms | 1 | 501.57 | 41.34 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.63 ms | 3 | 271.59 | 76.35 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.59 ms | 3 | 273.30 | 75.87 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.67 ms | 3 | 270.21 | 76.74 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.65 ms | 3 | 270.91 | 76.54 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.28 ms | 3 | 284.88 | 72.79 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.32 ms | 3 | 283.10 | 73.25 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.58 ms | 3 | 273.61 | 75.79 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.35 ms | 3 | 282.12 | 73.50 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.55 ms | 3 | 274.66 | 75.50 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.66 ms | 3 | 270.84 | 76.56 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.42 ms | 3 | 279.64 | 74.15 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.57 | 73.38 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1220.08 | 17.00 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1195.82 | 17.34 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1216.20 | 17.05 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 374.00 us | 0 | 5544.36 | 3.74 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 723.61 | 28.66 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 725.85 | 28.57 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 711.55 | 29.14 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 713.67 | 29.06 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 723.52 | 28.66 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 711.68 | 29.14 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 547.55 us | 0 | 3787.06 | 5.48 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 547.12 us | 0 | 3790.06 | 5.47 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 567.70 us | 0 | 3652.63 | 5.68 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 615.99 us | 0 | 3366.31 | 6.16 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1077.94 | 19.24 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.99 | 18.95 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1075.87 | 19.27 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1045.56 | 19.83 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.27 | 18.97 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1057.92 | 19.60 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.91 | 23.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 887.44 | 23.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 881.77 | 23.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 836.39 | 24.79 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 516.14 | 40.17 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.71 | 39.59 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.20 | 39.94 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.29 | 39.70 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 512.72 | 40.44 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.80 | 39.97 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 472.59 | 43.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.56 | 44.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 465.93 | 44.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.38 ms | 2 | 473.02 | 43.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.81 ms | 2 | 430.85 | 48.13 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.36 | 48.98 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.62 | 48.27 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.81 ms | 2 | 430.95 | 48.12 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.74 | 48.36 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.44 | 48.29 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.31 ms | 3 | 283.82 | 73.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.27 ms | 3 | 285.04 | 72.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.24 ms | 3 | 286.48 | 72.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.33 ms | 3 | 282.93 | 73.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 296.87 | 69.85 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 294.98 | 70.30 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.73 | 69.88 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.34 | 70.21 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.75 | 70.11 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.07 ms | 3 | 293.38 | 70.68 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.87 ms | 3 | 263.32 | 78.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.90 ms | 3 | 262.48 | 79.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.10 ms | 3 | 255.85 | 81.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.98 ms | 3 | 259.75 | 79.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.07 ms | 3 | 293.46 | 70.66 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.12 | 70.03 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.85 | 69.85 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.99 | 70.06 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.22 | 70.00 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.11 ms | 3 | 291.73 | 71.08 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.97 ms | 4 | 231.27 | 89.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.93 ms | 4 | 232.14 | 89.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.90 ms | 4 | 233.06 | 88.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.93 ms | 4 | 232.24 | 89.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.76 ms | 4 | 236.82 | 87.56 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.71 ms | 4 | 238.09 | 87.09 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.76 ms | 4 | 236.74 | 87.59 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.84 ms | 4 | 234.67 | 88.36 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.84 ms | 4 | 234.62 | 88.38 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.91 ms | 4 | 232.79 | 89.08 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.10 ms | 3 | 255.85 | 81.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.11 ms | 3 | 255.73 | 81.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.97 ms | 3 | 260.02 | 79.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.09 ms | 3 | 256.38 | 80.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.68 ms | 4 | 214.21 | 96.80 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.77 ms | 4 | 212.16 | 97.74 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.78 ms | 4 | 212.00 | 97.81 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.70 ms | 4 | 213.68 | 97.04 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.64 ms | 4 | 215.11 | 96.40 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.67 ms | 4 | 214.35 | 96.74 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 869.57 | 23.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 864.40 | 23.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 882.49 | 23.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 854.33 | 24.27 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.50 | 40.62 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.31 | 40.48 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 520.32 | 39.85 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.20 | 39.79 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.02 | 39.80 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.52 | 39.99 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 786.37 | 26.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 773.83 | 26.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 787.04 | 26.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 778.25 | 26.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 778.54 | 26.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 774.00 | 26.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 601.68 us | 0 | 3446.37 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 603.72 us | 0 | 3434.73 | 6.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 601.53 us | 0 | 3447.21 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.76 ms | 3 | 306.88 | 67.57 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.90 ms | 3 | 300.53 | 69.00 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.85 ms | 3 | 302.68 | 68.51 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.45 ms | 3 | 321.49 | 64.50 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.53 ms | 3 | 275.36 | 75.31 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.52 ms | 3 | 275.73 | 75.21 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.65 ms | 3 | 270.90 | 76.54 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.57 ms | 3 | 273.86 | 75.72 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.61 ms | 3 | 272.33 | 76.14 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.58 ms | 3 | 273.63 | 75.78 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 551.02 us | 0 | 3763.23 | 5.51 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 567.80 us | 0 | 3651.96 | 5.68 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 552.33 us | 0 | 3754.31 | 5.52 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 610.92 us | 0 | 3394.23 | 6.11 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1083.05 | 19.15 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.36 | 19.04 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.63 | 19.03 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1066.10 | 19.45 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.02 | 18.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.55 | 19.17 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 639.24 us | 0 | 3243.87 | 6.39 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 639.74 us | 0 | 3241.33 | 6.40 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 639.52 us | 0 | 3242.45 | 6.40 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 697.56 us | 0 | 2972.65 | 6.98 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1008.03 | 20.57 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1039.32 | 19.95 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1037.56 | 19.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1030.47 | 20.12 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1038.33 | 19.97 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1031.42 | 20.10 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.18 ms | 1 | 653.10 | 31.75 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.20 ms | 1 | 647.95 | 32.00 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.22 ms | 1 | 643.47 | 32.23 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.16 ms | 1 | 655.92 | 31.61 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.70 ms | 2 | 440.92 | 47.03 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.67 | 45.11 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.63 ms | 2 | 447.41 | 46.35 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.43 ms | 2 | 467.56 | 44.35 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.36 | 44.95 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 459.20 | 45.16 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.94 ms | 3 | 298.86 | 69.38 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.88 ms | 3 | 301.60 | 68.75 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.21 ms | 3 | 287.63 | 72.09 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.24 ms | 3 | 286.59 | 72.36 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.05 ms | 5 | 172.05 | 120.52 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.01 ms | 5 | 172.69 | 120.08 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.78 ms | 5 | 175.97 | 117.84 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.79 ms | 5 | 175.85 | 117.92 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.95 ms | 5 | 173.46 | 119.54 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.76 ms | 5 | 176.33 | 117.60 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.50 ms | 0 | 1382.64 | 15.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1196.05 | 17.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1222.84 | 16.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 810.55 us | 0 | 2558.27 | 8.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 802.65 us | 0 | 2583.43 | 8.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 779.48 us | 0 | 2660.22 | 7.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 810.62 us | 0 | 2558.05 | 8.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.60 ms | 3 | 272.93 | 75.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.65 ms | 4 | 239.77 | 86.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.64 ms | 3 | 271.59 | 76.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.89 ms | 3 | 262.77 | 78.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.06 ms | 3 | 257.22 | 80.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.66 ms | 3 | 311.37 | 66.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 604.82 us | 0 | 3428.44 | 6.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 623.60 us | 0 | 3325.24 | 6.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 614.89 us | 0 | 3372.31 | 6.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.51 ms | 0 | 1371.20 | 15.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.56 ms | 0 | 1330.61 | 15.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.50 ms | 0 | 1381.03 | 15.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.56 | 19.01 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.97 | 18.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1106.44 | 18.74 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.06 | 19.20 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.25 | 18.73 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.65 | 18.96 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.65 | 19.19 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1095.86 | 18.92 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1108.21 | 18.71 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1105.99 | 18.75 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1054.07 | 19.67 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1044.46 | 19.85 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1074.86 | 19.29 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1069.67 | 19.39 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.07 | 18.66 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.00 | 18.63 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.24 | 18.63 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1109.74 | 18.69 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.54 | 18.66 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1101.59 | 18.82 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.22 ms | 1 | 643.86 | 32.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.33 ms | 1 | 623.29 | 33.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.25 ms | 1 | 638.12 | 32.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.03 ms | 1 | 514.15 | 40.33 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.04 ms | 1 | 513.14 | 40.41 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.12 ms | 1 | 502.73 | 41.25 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.08 ms | 1 | 508.60 | 40.77 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.26 | 40.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.32 | 40.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.08 ms | 1 | 508.65 | 40.77 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.19 ms | 2 | 494.67 | 41.92 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.63 ms | 3 | 271.61 | 76.34 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.61 ms | 3 | 272.40 | 76.12 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.66 ms | 3 | 270.64 | 76.62 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.56 ms | 3 | 274.41 | 75.57 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.29 ms | 3 | 284.27 | 72.94 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.45 ms | 3 | 278.27 | 74.52 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.44 ms | 3 | 278.79 | 74.38 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.56 ms | 3 | 274.29 | 75.60 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.87 ms | 3 | 263.50 | 78.70 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.80 ms | 3 | 265.68 | 78.05 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.64 ms | 3 | 271.31 | 76.43 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.49 ms | 3 | 276.86 | 74.90 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1170.37 | 17.72 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1215.87 | 17.05 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1220.30 | 16.99 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 370.17 us | 0 | 5601.71 | 3.70 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 728.39 | 28.47 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 729.40 | 28.43 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 705.78 | 29.38 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 708.25 | 29.28 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 722.69 | 28.69 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 727.30 | 28.51 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 550.39 us | 0 | 3767.52 | 5.50 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 548.00 us | 0 | 3783.93 | 5.48 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 547.89 us | 0 | 3784.72 | 5.48 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 614.50 us | 0 | 3374.45 | 6.15 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.55 | 19.08 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.09 | 19.02 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.96 | 19.06 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.28 | 19.02 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1048.81 | 19.77 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1073.62 | 19.31 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 881.46 | 23.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.36 ms | 1 | 880.49 | 23.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 860.02 | 24.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.54 ms | 1 | 814.80 | 25.45 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.14 | 40.65 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.63 | 40.61 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.36 | 40.79 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.65 | 40.93 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 507.99 | 40.82 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.50 | 41.02 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.40 ms | 2 | 471.43 | 43.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.80 | 44.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.40 ms | 2 | 471.23 | 44.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.42 ms | 2 | 468.83 | 44.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.39 | 48.52 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.81 ms | 2 | 430.98 | 48.11 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.28 | 48.19 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.58 | 48.16 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.61 | 48.27 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.05 | 48.33 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.36 ms | 3 | 281.66 | 73.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.28 ms | 3 | 284.69 | 72.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.80 | 72.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.38 ms | 3 | 280.86 | 73.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 295.05 | 70.28 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.11 ms | 3 | 291.66 | 71.10 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.11 ms | 3 | 291.69 | 71.09 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.07 ms | 3 | 293.32 | 70.69 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.13 ms | 3 | 290.65 | 71.34 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.12 ms | 3 | 291.18 | 71.21 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.83 ms | 3 | 264.83 | 78.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.87 ms | 3 | 263.31 | 78.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.54 ms | 4 | 242.68 | 85.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.27 ms | 3 | 250.74 | 82.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.13 ms | 3 | 290.97 | 71.27 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.21 ms | 3 | 287.65 | 72.09 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.17 ms | 3 | 289.21 | 71.70 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.07 ms | 3 | 293.24 | 70.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.07 ms | 3 | 293.12 | 70.74 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.08 ms | 3 | 292.72 | 70.84 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.02 ms | 4 | 229.94 | 90.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.12 ms | 4 | 227.31 | 91.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.97 ms | 4 | 231.15 | 89.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.26 ms | 4 | 223.99 | 92.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.82 ms | 4 | 235.09 | 88.21 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.73 ms | 4 | 237.40 | 87.35 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.69 ms | 4 | 238.57 | 86.92 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.70 ms | 4 | 238.41 | 86.98 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.72 ms | 4 | 237.91 | 87.16 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.72 ms | 4 | 237.88 | 87.17 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.10 ms | 3 | 255.98 | 81.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.51 ms | 4 | 243.70 | 85.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.24 ms | 3 | 251.69 | 82.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.21 ms | 3 | 252.47 | 82.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.19 ms | 4 | 203.58 | 101.86 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.41 ms | 5 | 199.23 | 104.08 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.25 ms | 4 | 202.22 | 102.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.09 ms | 4 | 205.57 | 100.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.97 ms | 4 | 207.96 | 99.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.12 ms | 4 | 204.86 | 101.22 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.33 ms | 1 | 888.20 | 23.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 881.43 | 23.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 852.47 | 24.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 863.47 | 24.01 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.69 | 39.67 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 524.01 | 39.57 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.91 | 39.65 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 522.98 | 39.65 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.79 | 39.66 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.47 | 39.69 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 772.92 | 26.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.62 ms | 1 | 792.16 | 26.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.70 ms | 1 | 768.55 | 26.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.78 ms | 1 | 745.74 | 27.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.65 ms | 1 | 782.27 | 26.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 774.33 | 26.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 600.63 us | 0 | 3452.40 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 610.66 us | 0 | 3395.68 | 6.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 602.23 us | 0 | 3443.21 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.63 | 68.29 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.72 ms | 3 | 308.52 | 67.21 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.74 ms | 3 | 307.82 | 67.37 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.34 ms | 3 | 327.24 | 63.37 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.62 ms | 3 | 272.21 | 76.18 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.61 ms | 3 | 272.62 | 76.06 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.61 ms | 3 | 272.35 | 76.14 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.58 ms | 3 | 273.54 | 75.81 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.57 ms | 3 | 274.01 | 75.68 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.72 ms | 3 | 268.71 | 77.17 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 548.03 us | 0 | 3783.71 | 5.48 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 554.13 us | 0 | 3742.06 | 5.54 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 549.89 us | 0 | 3770.90 | 5.50 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 624.20 us | 0 | 3322.03 | 6.24 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.98 | 18.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.79 | 19.10 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.69 | 18.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.32 | 19.02 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1056.23 | 19.63 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.43 | 19.07 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 662.45 us | 0 | 3130.20 | 6.62 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 677.82 us | 0 | 3059.24 | 6.78 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 666.26 us | 0 | 3112.32 | 6.66 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 762.60 us | 0 | 2719.12 | 7.63 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.09 ms | 1 | 991.73 | 20.91 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.10 ms | 1 | 987.63 | 21.00 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1030.72 | 20.12 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1051.29 | 19.72 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 997.96 | 20.78 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1022.42 | 20.28 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 671.00 | 30.90 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.25 ms | 1 | 638.82 | 32.46 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.19 ms | 1 | 650.97 | 31.85 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.17 ms | 1 | 654.25 | 31.69 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 462.20 | 44.86 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.67 | 44.92 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.60 | 45.22 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 465.21 | 44.57 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.82 | 44.90 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.56 ms | 2 | 455.05 | 45.57 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.44 | 69.72 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.91 ms | 3 | 299.94 | 69.13 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.93 ms | 3 | 299.27 | 69.29 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.77 | 70.11 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.95 ms | 5 | 173.46 | 119.55 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.09 ms | 5 | 171.56 | 120.86 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.76 ms | 5 | 176.38 | 117.57 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.81 ms | 5 | 175.63 | 118.06 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.09 ms | 5 | 171.58 | 120.86 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.14 | 117.72 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 461.11 | 44.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 452.17 | 45.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.74 | 44.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 816.53 us | 0 | 2539.53 | 8.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 767.22 us | 0 | 2702.76 | 7.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 811.45 us | 0 | 2555.43 | 8.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 843.95 us | 0 | 2457.01 | 8.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.51 | 84.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.41 ms | 3 | 279.99 | 74.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.97 ms | 3 | 260.18 | 79.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.88 ms | 3 | 263.12 | 78.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.27 | 69.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 309.16 | 67.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 601.71 us | 0 | 3446.18 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 660.22 us | 0 | 3140.79 | 6.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 622.59 us | 0 | 3330.60 | 6.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.18 ms | 1 | 949.41 | 21.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.25 ms | 1 | 921.10 | 22.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.25 ms | 1 | 920.09 | 22.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.85 ms | 0 | 1120.83 | 18.50 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.12 | 19.00 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1100.33 | 18.85 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.24 | 18.73 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.90 | 18.85 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1114.12 | 18.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.55 | 18.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.62 | 19.17 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1106.65 | 18.74 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1116.93 | 18.57 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1108.01 | 18.71 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1114.21 | 18.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.89 | 19.11 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1116.59 | 18.57 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1114.30 | 18.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.62 | 19.17 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1104.16 | 18.78 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1105.58 | 18.76 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1103.79 | 18.79 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1117.07 | 18.56 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.20 ms | 1 | 647.13 | 32.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.21 ms | 1 | 646.82 | 32.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.27 ms | 1 | 633.85 | 32.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.04 ms | 1 | 513.66 | 40.37 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.07 ms | 1 | 509.49 | 40.70 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.09 ms | 1 | 507.09 | 40.89 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.16 ms | 2 | 499.05 | 41.55 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.12 ms | 1 | 503.87 | 41.15 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.08 ms | 1 | 507.71 | 40.84 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.06 ms | 1 | 510.31 | 40.63 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.02 ms | 1 | 515.36 | 40.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.57 ms | 3 | 273.89 | 75.71 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.69 ms | 3 | 269.51 | 76.94 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.64 ms | 3 | 271.41 | 76.40 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.57 ms | 3 | 273.77 | 75.74 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.38 ms | 3 | 281.11 | 73.76 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.29 ms | 3 | 284.27 | 72.95 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.31 ms | 3 | 283.49 | 73.15 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.57 | 73.38 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.56 ms | 3 | 274.28 | 75.60 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.64 ms | 3 | 271.30 | 76.43 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.48 ms | 3 | 277.32 | 74.77 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.44 ms | 3 | 278.76 | 74.39 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1214.42 | 17.07 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1174.70 | 17.65 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1210.95 | 17.12 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 380.81 us | 0 | 5445.22 | 3.81 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.88 ms | 1 | 720.18 | 28.79 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 722.46 | 28.70 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 724.15 | 28.64 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.88 ms | 1 | 719.39 | 28.82 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 711.78 | 29.13 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 724.27 | 28.63 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 554.95 us | 0 | 3736.55 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 556.48 us | 0 | 3726.31 | 5.56 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 553.08 us | 0 | 3749.17 | 5.53 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 629.09 us | 0 | 3296.19 | 6.29 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.48 | 19.05 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.53 | 19.10 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.00 | 19.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1051.33 | 19.72 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.03 | 19.11 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1071.06 | 19.36 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 883.39 | 23.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.42 ms | 1 | 855.14 | 24.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.36 ms | 1 | 880.45 | 23.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.54 ms | 1 | 816.50 | 25.40 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.46 | 40.78 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.95 | 40.66 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.17 ms | 2 | 497.42 | 41.69 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.15 ms | 1 | 500.15 | 41.46 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 506.32 | 40.95 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.12 ms | 1 | 503.88 | 41.15 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.97 | 45.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.91 | 44.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.77 | 44.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 466.92 | 44.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.98 ms | 2 | 416.69 | 49.76 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 417.90 | 49.62 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.01 ms | 2 | 414.20 | 50.06 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.80 | 48.47 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.51 | 48.28 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.22 | 48.20 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.37 ms | 3 | 281.18 | 73.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.00 | 72.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.29 ms | 3 | 284.36 | 72.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.69 | 72.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.89 | 69.61 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 294.02 | 70.52 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.85 | 70.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 294.15 | 70.49 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.79 | 69.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.46 | 70.18 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.93 ms | 3 | 261.55 | 79.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.92 ms | 3 | 261.75 | 79.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.85 ms | 3 | 264.15 | 78.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.02 ms | 3 | 258.51 | 80.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.72 | 69.88 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.13 ms | 3 | 290.88 | 71.29 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.63 | 69.67 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.36 | 69.97 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.33 | 70.21 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 294.22 | 70.48 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.94 ms | 4 | 232.00 | 89.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.89 ms | 4 | 233.24 | 88.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.01 ms | 4 | 230.06 | 90.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.12 ms | 4 | 227.41 | 91.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.86 ms | 4 | 234.08 | 88.58 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.76 ms | 4 | 236.74 | 87.59 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.80 ms | 4 | 235.51 | 88.05 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.76 ms | 4 | 236.80 | 87.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.79 ms | 4 | 235.98 | 87.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.70 ms | 4 | 238.32 | 87.01 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.05 ms | 3 | 257.73 | 80.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.98 ms | 3 | 259.82 | 79.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.05 ms | 3 | 257.51 | 80.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.06 ms | 3 | 257.18 | 80.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.59 ms | 4 | 216.22 | 95.90 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.62 ms | 4 | 215.65 | 96.16 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.86 ms | 4 | 210.34 | 98.58 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.99 ms | 4 | 207.51 | 99.93 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.71 ms | 4 | 213.46 | 97.14 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.71 ms | 4 | 213.66 | 97.05 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 884.85 | 23.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 860.27 | 24.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 883.37 | 23.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 837.49 | 24.76 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.46 | 40.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.59 | 39.76 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.34 | 40.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.89 | 40.35 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.94 | 39.88 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.28 | 40.32 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.72 ms | 1 | 761.21 | 27.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 786.65 | 26.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 786.04 | 26.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.69 ms | 1 | 771.50 | 26.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 772.69 | 26.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 778.57 | 26.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 602.79 us | 0 | 3440.00 | 6.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 622.91 us | 0 | 3328.91 | 6.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 602.85 us | 0 | 3439.68 | 6.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 309.21 | 67.06 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.69 ms | 3 | 310.06 | 66.88 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.77 ms | 3 | 306.28 | 67.70 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.23 ms | 3 | 332.72 | 62.32 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.57 ms | 3 | 274.00 | 75.68 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.53 ms | 3 | 275.39 | 75.30 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.92 ms | 3 | 261.80 | 79.20 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.91 ms | 3 | 262.03 | 79.14 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.66 ms | 3 | 270.70 | 76.60 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 274.88 | 75.44 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 552.56 us | 0 | 3752.70 | 5.53 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 557.80 us | 0 | 3717.43 | 5.58 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 550.96 us | 0 | 3763.60 | 5.51 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 634.02 us | 0 | 3270.53 | 6.34 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.36 | 19.11 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1083.25 | 19.14 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1060.10 | 19.56 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1065.26 | 19.47 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1050.56 | 19.74 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1068.91 | 19.40 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 661.37 us | 0 | 3135.29 | 6.61 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 640.54 us | 0 | 3237.29 | 6.41 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 637.82 us | 0 | 3251.07 | 6.38 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 774.63 us | 0 | 2676.89 | 7.75 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1040.35 | 19.93 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1036.40 | 20.01 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1042.46 | 19.89 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1000.37 | 20.73 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1002.35 | 20.69 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1023.78 | 20.25 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 668.58 | 31.01 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.21 ms | 1 | 646.80 | 32.06 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.26 ms | 1 | 635.40 | 32.63 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.19 ms | 1 | 650.82 | 31.86 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.60 ms | 2 | 451.16 | 45.96 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 459.02 | 45.17 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 462.06 | 44.88 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 462.29 | 44.86 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.35 | 45.34 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 459.24 | 45.15 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.69 | 68.28 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.87 ms | 3 | 301.91 | 68.68 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.73 | 68.27 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.11 ms | 3 | 291.77 | 71.07 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.31 ms | 5 | 168.39 | 123.14 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.02 ms | 5 | 172.44 | 120.25 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.87 ms | 5 | 174.74 | 118.67 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.78 ms | 5 | 176.08 | 117.76 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.02 ms | 5 | 172.54 | 120.18 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.04 | 117.13 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.70 ms | 2 | 441.07 | 47.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.66 ms | 2 | 445.12 | 46.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.78 ms | 2 | 433.81 | 47.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 771.85 us | 0 | 2686.52 | 7.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 786.26 us | 0 | 2637.30 | 7.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 797.91 us | 0 | 2598.78 | 7.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 810.03 us | 0 | 2559.90 | 8.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.33 | 70.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.35 | 69.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.57 ms | 3 | 315.80 | 65.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.56 ms | 3 | 316.03 | 65.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.38 ms | 4 | 247.30 | 83.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.95 ms | 3 | 260.92 | 79.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 639.34 us | 0 | 3243.33 | 6.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 601.52 us | 0 | 3447.28 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 622.44 us | 0 | 3331.43 | 6.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.51 ms | 0 | 1372.05 | 15.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.54 ms | 0 | 1350.15 | 15.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.50 ms | 0 | 1385.78 | 14.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.66 | 18.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.36 | 19.21 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1109.21 | 18.69 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1113.46 | 18.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1106.77 | 18.74 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.94 | 18.63 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1100.38 | 18.84 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1104.12 | 18.78 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1114.67 | 18.60 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1105.16 | 18.76 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.20 | 18.86 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1103.42 | 18.79 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.57 | 18.65 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1077.90 | 19.24 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1109.36 | 18.69 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1067.30 | 19.43 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1108.10 | 18.71 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.40 | 19.21 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1073.69 | 19.31 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1102.89 | 18.80 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.76 ms | 2 | 360.31 | 57.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 5.77 ms | 2 | 359.33 | 57.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 5.88 ms | 2 | 352.88 | 58.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.04 ms | 1 | 513.03 | 40.42 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.06 ms | 1 | 510.43 | 40.62 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.15 ms | 2 | 499.83 | 41.49 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.04 ms | 1 | 513.68 | 40.37 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.17 ms | 2 | 497.84 | 41.65 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.77 | 40.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.12 ms | 1 | 503.35 | 41.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.03 ms | 1 | 514.86 | 40.28 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.64 ms | 3 | 271.58 | 76.35 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.65 ms | 3 | 270.94 | 76.53 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.55 ms | 3 | 274.80 | 75.46 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.64 ms | 3 | 271.30 | 76.43 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 282.78 | 73.33 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.50 ms | 3 | 276.39 | 75.02 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.51 ms | 3 | 275.94 | 75.15 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.44 ms | 3 | 278.78 | 74.38 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.70 ms | 3 | 269.23 | 77.02 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.71 ms | 3 | 268.88 | 77.12 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.38 ms | 3 | 280.88 | 73.83 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.46 ms | 3 | 278.00 | 74.59 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1191.64 | 17.40 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.78 ms | 0 | 1165.98 | 17.78 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1168.84 | 17.74 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 373.47 us | 0 | 5552.22 | 3.73 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 718.46 | 28.86 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 722.72 | 28.69 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 718.64 | 28.85 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 718.69 | 28.85 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.92 ms | 1 | 710.88 | 29.17 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 699.83 | 29.63 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 556.45 us | 0 | 3726.47 | 5.56 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 554.07 us | 0 | 3742.46 | 5.54 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 553.29 us | 0 | 3747.78 | 5.53 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 613.54 us | 0 | 3379.74 | 6.14 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1060.91 | 19.55 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1094.66 | 18.94 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1056.16 | 19.63 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1094.29 | 18.95 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1049.91 | 19.75 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1077.71 | 19.24 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 853.37 | 24.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 886.47 | 23.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 874.85 | 23.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 850.17 | 24.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 512.95 | 40.42 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 517.77 | 40.05 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.38 | 39.62 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.80 | 40.60 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 513.92 | 40.35 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.21 | 39.71 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 464.09 | 44.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 472.65 | 43.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.43 ms | 2 | 468.03 | 44.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.72 | 44.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.01 | 48.22 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.74 | 48.25 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.35 | 48.52 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.24 | 48.20 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.92 ms | 2 | 421.58 | 49.19 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 427.10 | 48.55 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.29 ms | 3 | 284.56 | 72.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.37 ms | 3 | 281.50 | 73.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.36 ms | 3 | 281.93 | 73.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.38 ms | 3 | 280.96 | 73.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.08 ms | 3 | 292.80 | 70.82 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.19 | 69.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.96 | 69.59 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.58 | 69.68 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.90 | 70.55 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 296.98 | 69.82 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.86 ms | 3 | 263.69 | 78.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.86 ms | 3 | 263.67 | 78.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.10 ms | 3 | 255.96 | 81.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.85 ms | 3 | 264.10 | 78.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 294.20 | 70.48 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.57 | 70.39 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 294.27 | 70.47 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.47 | 69.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.77 | 69.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.62 | 69.91 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.97 ms | 4 | 231.22 | 89.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.05 ms | 4 | 229.23 | 90.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.01 ms | 4 | 230.10 | 90.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.18 ms | 4 | 225.77 | 91.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.04 ms | 4 | 229.46 | 90.37 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.89 ms | 4 | 233.37 | 88.85 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.71 ms | 4 | 237.95 | 87.15 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.76 ms | 4 | 236.59 | 87.64 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.73 ms | 4 | 237.62 | 87.26 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.92 ms | 4 | 232.55 | 89.17 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.16 ms | 3 | 254.02 | 81.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.33 ms | 4 | 248.91 | 83.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.07 ms | 3 | 256.97 | 80.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.16 ms | 3 | 253.99 | 81.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.67 ms | 4 | 214.50 | 96.67 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.61 ms | 4 | 215.88 | 96.05 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.76 ms | 4 | 212.39 | 97.63 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.66 ms | 4 | 214.63 | 96.61 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.64 ms | 4 | 215.01 | 96.44 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.76 ms | 4 | 212.44 | 97.61 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 882.25 | 23.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 865.70 | 23.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 882.43 | 23.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 835.98 | 24.80 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.12 ms | 1 | 502.80 | 41.24 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.19 | 39.71 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.17 | 41.05 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.71 | 40.21 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 520.26 | 39.86 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 520.31 | 39.85 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 785.84 | 26.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 774.93 | 26.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 786.69 | 26.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 28.65 us | 0 | 72369.39 | 286.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 28.45 us | 0 | 72878.08 | 284.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 26.39 us | 0 | 78560.33 | 263.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 602.71 us | 0 | 3440.44 | 6.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 601.29 us | 0 | 3448.60 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 611.74 us | 0 | 3389.67 | 6.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.53 | 70.40 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.93 ms | 3 | 299.20 | 69.30 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.89 ms | 3 | 301.13 | 68.86 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.22 ms | 2 | 333.35 | 62.20 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.52 ms | 3 | 275.87 | 75.16 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.59 ms | 3 | 273.22 | 75.89 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.55 ms | 3 | 274.79 | 75.46 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.55 ms | 3 | 274.48 | 75.55 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.57 ms | 3 | 273.87 | 75.71 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.70 ms | 3 | 269.40 | 76.97 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 551.91 us | 0 | 3757.13 | 5.52 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 565.52 us | 0 | 3666.68 | 5.66 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 573.72 us | 0 | 3614.28 | 5.74 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 690.72 us | 0 | 3002.07 | 6.91 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.29 | 18.91 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1075.26 | 19.28 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1063.81 | 19.49 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1077.08 | 19.25 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1058.13 | 19.60 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.06 | 19.06 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 641.40 us | 0 | 3232.94 | 6.41 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 638.42 us | 0 | 3248.04 | 6.38 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 742.81 us | 0 | 2791.57 | 7.43 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 730.21 us | 0 | 2839.72 | 7.30 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1038.30 | 19.97 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.09 ms | 1 | 993.22 | 20.88 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.76 | 19.81 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1025.72 | 20.22 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1031.12 | 20.11 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1042.12 | 19.90 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.19 ms | 1 | 650.58 | 31.87 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 669.74 | 30.96 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 668.39 | 31.02 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.17 ms | 1 | 653.31 | 31.74 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.88 | 44.70 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.64 | 45.41 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.86 | 44.61 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.85 | 45.19 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.41 | 45.04 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.69 | 45.40 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.88 ms | 3 | 301.22 | 68.84 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.89 ms | 3 | 301.15 | 68.86 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.87 ms | 3 | 301.91 | 68.68 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.16 ms | 3 | 289.56 | 71.61 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.29 ms | 5 | 168.66 | 122.94 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.08 ms | 5 | 171.71 | 120.76 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.75 ms | 5 | 176.45 | 117.52 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.30 | 118.29 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.98 ms | 5 | 173.14 | 119.76 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.56 | 117.44 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.20 ms | 2 | 493.84 | 41.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.70 | 45.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.61 ms | 2 | 449.54 | 46.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 768.32 us | 0 | 2698.86 | 7.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 783.17 us | 0 | 2647.71 | 7.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 792.07 us | 0 | 2617.95 | 7.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 813.62 us | 0 | 2548.60 | 8.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.55 ms | 3 | 274.77 | 75.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.71 ms | 4 | 237.94 | 87.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.44 | 73.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.52 ms | 3 | 275.91 | 75.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.79 ms | 4 | 235.80 | 87.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.80 ms | 3 | 265.87 | 77.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 603.72 us | 0 | 3434.68 | 6.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 602.80 us | 0 | 3439.92 | 6.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 603.94 us | 0 | 3433.45 | 6.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.50 ms | 0 | 1386.30 | 14.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.50 ms | 0 | 1379.76 | 15.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.49 ms | 0 | 1391.07 | 14.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1114.69 | 18.60 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1076.69 | 19.26 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.49 | 18.66 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1110.29 | 18.68 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1102.56 | 18.81 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.97 | 19.02 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.23 | 18.66 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1114.31 | 18.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1103.79 | 18.79 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.89 | 18.63 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1059.11 | 19.58 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1114.46 | 18.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1075.68 | 19.28 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1115.26 | 18.59 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1078.19 | 19.23 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1115.48 | 18.59 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1077.32 | 19.25 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1116.54 | 18.57 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.45 | 18.98 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.09 ms | 1 | 994.31 | 20.85 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.28 ms | 1 | 632.29 | 32.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.20 ms | 1 | 647.35 | 32.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.30 ms | 1 | 627.84 | 33.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.03 ms | 1 | 514.96 | 40.27 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.36 | 40.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.07 ms | 1 | 509.08 | 40.73 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.06 ms | 1 | 511.33 | 40.55 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.11 ms | 1 | 504.70 | 41.09 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.07 ms | 1 | 509.18 | 40.72 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.11 ms | 1 | 504.03 | 41.14 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.05 ms | 1 | 512.40 | 40.47 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.61 ms | 3 | 272.51 | 76.09 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.61 ms | 3 | 272.54 | 76.08 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.56 ms | 3 | 274.17 | 75.63 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.69 ms | 3 | 269.76 | 76.87 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.54 ms | 3 | 275.14 | 75.37 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.19 | 73.74 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.38 ms | 3 | 280.96 | 73.80 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.27 ms | 3 | 285.07 | 72.74 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.59 ms | 3 | 273.09 | 75.93 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.53 ms | 3 | 275.28 | 75.33 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 282.83 | 73.32 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.35 ms | 3 | 282.11 | 73.50 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1220.06 | 17.00 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1190.67 | 17.42 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1178.65 | 17.59 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 377.03 us | 0 | 5499.86 | 3.77 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 722.04 | 28.72 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 723.82 | 28.65 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 727.66 | 28.50 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 725.55 | 28.58 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 726.71 | 28.53 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.92 ms | 1 | 711.35 | 29.15 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 546.84 us | 0 | 3791.95 | 5.47 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 544.30 us | 0 | 3809.69 | 5.44 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 562.08 us | 0 | 3689.18 | 5.62 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 605.13 us | 0 | 3426.67 | 6.05 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.46 | 19.00 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1097.83 | 18.89 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1094.85 | 18.94 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1058.44 | 19.59 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1062.50 | 19.52 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.92 | 18.96 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 852.41 | 24.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 884.55 | 23.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 883.39 | 23.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.42 ms | 1 | 855.49 | 24.24 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 513.95 | 40.35 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.42 | 39.77 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.88 | 39.81 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.34 | 40.00 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.37 | 39.92 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 517.27 | 40.09 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 470.44 | 44.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.40 ms | 2 | 471.70 | 43.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 472.32 | 43.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 470.17 | 44.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.23 | 48.88 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.78 | 49.40 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.90 | 49.27 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.69 | 48.37 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.40 | 49.32 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.24 | 49.11 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.39 ms | 3 | 280.43 | 73.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.46 | 72.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.38 ms | 3 | 280.82 | 73.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.40 ms | 3 | 280.35 | 73.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.10 ms | 3 | 291.97 | 71.02 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.10 ms | 3 | 292.22 | 70.96 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.44 | 69.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.12 ms | 3 | 291.25 | 71.20 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.09 ms | 3 | 292.32 | 70.94 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.14 ms | 3 | 290.61 | 71.35 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.88 ms | 3 | 263.14 | 78.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.87 ms | 3 | 263.57 | 78.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.93 ms | 3 | 261.49 | 79.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.93 ms | 3 | 261.57 | 79.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.14 ms | 3 | 290.38 | 71.41 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.35 | 69.97 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.13 ms | 3 | 290.73 | 71.32 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.20 ms | 3 | 287.85 | 72.04 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.21 ms | 3 | 287.57 | 72.11 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.91 | 70.55 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.94 ms | 4 | 231.87 | 89.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.97 ms | 4 | 231.23 | 89.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.89 ms | 4 | 233.35 | 88.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.01 ms | 4 | 230.08 | 90.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.68 ms | 4 | 238.79 | 86.84 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.72 ms | 4 | 237.76 | 87.21 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.78 ms | 4 | 236.06 | 87.84 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.79 ms | 4 | 235.94 | 87.89 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.83 ms | 4 | 234.71 | 88.35 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.93 ms | 4 | 232.19 | 89.31 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.75 ms | 4 | 237.03 | 87.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.53 ms | 4 | 242.97 | 85.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.61 ms | 4 | 240.86 | 86.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.27 ms | 3 | 250.87 | 82.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.01 ms | 4 | 207.21 | 100.07 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.91 ms | 4 | 209.24 | 99.10 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.95 ms | 4 | 208.40 | 99.50 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.88 ms | 4 | 209.95 | 98.77 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.79 ms | 4 | 211.86 | 97.88 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.95 ms | 4 | 208.36 | 99.52 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 876.09 | 23.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 871.47 | 23.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.63 | 23.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 862.08 | 24.05 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.55 | 39.76 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.39 | 39.77 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.04 | 40.42 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.21 ms | 2 | 493.00 | 42.06 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.05 | 40.90 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 516.42 | 40.15 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 785.38 | 26.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 788.51 | 26.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 787.28 | 26.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.67 ms | 1 | 776.25 | 26.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.71 ms | 1 | 765.09 | 27.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 779.43 | 26.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 604.23 us | 0 | 3431.78 | 6.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 600.17 us | 0 | 3455.04 | 6.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 601.87 us | 0 | 3445.25 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 309.12 | 67.08 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.81 ms | 3 | 304.34 | 68.13 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.81 ms | 3 | 304.65 | 68.06 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.30 ms | 3 | 329.14 | 63.00 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.55 ms | 3 | 274.81 | 75.46 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.70 ms | 3 | 269.32 | 76.99 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 274.90 | 75.43 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.13 | 75.37 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.58 ms | 3 | 273.67 | 75.77 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.55 ms | 3 | 274.78 | 75.46 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 549.69 us | 0 | 3772.29 | 5.50 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 571.38 us | 0 | 3629.13 | 5.71 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 547.51 us | 0 | 3787.34 | 5.48 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 632.89 us | 0 | 3276.40 | 6.33 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.57 | 18.91 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1075.01 | 19.29 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.50 | 19.03 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.77 | 19.17 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.47 | 19.07 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1034.04 | 20.05 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 627.87 us | 0 | 3302.59 | 6.28 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 638.84 us | 0 | 3245.87 | 6.39 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 647.94 us | 0 | 3200.32 | 6.48 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 731.73 us | 0 | 2833.82 | 7.32 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 996.43 | 20.81 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1011.65 | 20.50 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1004.16 | 20.65 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 ms | 0 | 1017.74 | 20.37 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1048.59 | 19.78 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1000.09 | 20.73 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 671.89 | 30.86 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.17 ms | 1 | 653.17 | 31.75 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 670.30 | 30.94 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.19 ms | 1 | 651.01 | 31.85 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 460.00 | 45.08 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.47 | 44.84 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.63 ms | 2 | 448.17 | 46.27 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.76 | 45.00 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.94 | 45.18 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.65 ms | 2 | 445.59 | 46.54 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.38 | 69.50 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.84 ms | 3 | 303.21 | 68.39 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.93 ms | 3 | 299.31 | 69.28 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.09 ms | 3 | 292.36 | 70.93 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.99 ms | 5 | 172.96 | 119.89 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.00 ms | 5 | 172.84 | 119.97 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.75 ms | 5 | 176.47 | 117.50 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.80 ms | 5 | 175.78 | 117.97 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.10 ms | 5 | 171.43 | 120.96 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.73 | 117.33 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.06 ms | 2 | 409.79 | 50.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.37 | 49.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.45 | 48.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 790.85 us | 0 | 2622.00 | 7.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 775.18 us | 0 | 2674.99 | 7.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 814.22 us | 0 | 2546.74 | 8.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 806.94 us | 0 | 2569.71 | 8.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.57 ms | 4 | 241.90 | 85.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.82 ms | 4 | 235.21 | 88.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.01 ms | 3 | 258.84 | 80.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.89 ms | 3 | 262.95 | 78.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.66 ms | 4 | 239.44 | 86.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.85 ms | 3 | 264.06 | 78.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 602.80 us | 0 | 3439.96 | 6.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 611.25 us | 0 | 3392.39 | 6.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 604.88 us | 0 | 3428.11 | 6.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.61 ms | 0 | 1290.13 | 16.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.61 ms | 0 | 1287.02 | 16.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.61 ms | 0 | 1287.89 | 16.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1117.06 | 18.56 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1109.63 | 18.69 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1116.73 | 18.57 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1109.63 | 18.69 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.82 | 18.85 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.41 | 19.12 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.42 | 18.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.79 | 18.72 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1104.83 | 18.77 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1110.12 | 18.68 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1115.10 | 18.60 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.85 ms | 0 | 1120.02 | 18.51 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1101.02 | 18.83 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.64 | 18.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.85 ms | 0 | 1119.72 | 18.52 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1083.72 | 19.13 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1116.90 | 18.57 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1117.53 | 18.56 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.75 | 19.03 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1097.87 | 18.89 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.93 ms | 1 | 527.40 | 39.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.01 | 39.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.31 | 40.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
