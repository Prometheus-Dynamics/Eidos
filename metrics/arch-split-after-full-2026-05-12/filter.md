# Eidos filter Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.01 ms | 1 | 517.73 | 40.05 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.01 ms | 1 | 516.89 | 40.12 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 516.05 | 40.18 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.00 ms | 1 | 518.28 | 40.01 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.06 ms | 1 | 510.33 | 40.63 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 3.99 ms | 1 | 519.30 | 39.93 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.00 ms | 1 | 518.07 | 40.03 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.99 ms | 1 | 519.16 | 39.94 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.39 ms | 3 | 280.48 | 73.93 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.42 ms | 3 | 279.34 | 74.23 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.32 ms | 3 | 283.34 | 73.18 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.39 ms | 3 | 280.74 | 73.86 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.57 | 73.38 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.37 | 73.70 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.43 ms | 3 | 278.92 | 74.34 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.47 ms | 3 | 277.48 | 74.73 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.39 ms | 3 | 280.65 | 73.88 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.35 ms | 3 | 281.97 | 73.54 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.36 ms | 3 | 281.79 | 73.59 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.39 ms | 3 | 280.51 | 73.92 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1232.78 | 16.82 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1243.49 | 16.68 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1252.77 | 16.55 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 398.86 us | 0 | 5198.80 | 3.99 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 731.52 | 28.35 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 731.52 | 28.35 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 730.83 | 28.37 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 726.56 | 28.54 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 715.46 | 28.98 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 722.38 | 28.71 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 556.75 us | 0 | 3724.47 | 5.57 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 581.54 us | 0 | 3565.71 | 5.82 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 557.44 us | 0 | 3719.84 | 5.57 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 611.55 us | 0 | 3390.72 | 6.12 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1098.24 | 18.88 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1098.30 | 18.88 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1097.86 | 18.89 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.71 | 18.91 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.11 | 19.02 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.57 | 18.91 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 884.99 | 23.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 883.95 | 23.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 884.94 | 23.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 867.58 | 23.90 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.75 | 39.59 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.69 | 40.37 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.23 | 40.72 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.32 | 40.01 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.51 | 39.91 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.88 | 40.20 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.55 ms | 2 | 456.08 | 45.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.27 | 45.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.55 ms | 2 | 455.79 | 45.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.70 ms | 2 | 441.19 | 47.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.26 ms | 2 | 394.08 | 52.62 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.51 | 52.83 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.39 ms | 2 | 384.72 | 53.90 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 388.97 | 53.31 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.39 ms | 2 | 384.93 | 53.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.13 ms | 2 | 403.93 | 51.34 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 285.88 | 72.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.13 | 72.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.31 ms | 3 | 283.69 | 73.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.30 | 73.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.49 | 72.63 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.59 | 72.61 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.20 ms | 3 | 288.09 | 71.98 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.53 | 72.62 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.16 | 72.46 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.22 ms | 3 | 287.29 | 72.18 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.90 ms | 3 | 262.62 | 78.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.42 ms | 4 | 246.40 | 84.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.00 ms | 3 | 259.32 | 79.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.92 ms | 3 | 261.93 | 79.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.19 | 72.46 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.50 | 72.63 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.23 | 73.21 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.10 | 72.48 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.43 ms | 3 | 279.25 | 74.26 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.43 ms | 3 | 278.95 | 74.34 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.70 ms | 4 | 238.29 | 87.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.34 | 84.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.63 | 84.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 243.82 | 85.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.23 ms | 4 | 224.78 | 92.25 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.24 ms | 4 | 224.52 | 92.36 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.13 ms | 4 | 227.21 | 91.26 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.17 ms | 4 | 226.16 | 91.69 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.16 ms | 4 | 226.44 | 91.58 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.14 ms | 4 | 226.99 | 91.35 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 11.30 ms | 5 | 183.52 | 112.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.29 ms | 4 | 223.24 | 92.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.35 ms | 4 | 221.85 | 93.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.59 ms | 4 | 216.24 | 95.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.00 ms | 5 | 188.43 | 110.04 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.01 ms | 5 | 188.26 | 110.15 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.95 ms | 5 | 189.39 | 109.49 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.48 | 111.20 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.98 ms | 5 | 188.91 | 109.77 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.05 ms | 5 | 187.71 | 110.47 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 875.06 | 23.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 882.24 | 23.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 861.64 | 24.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 868.88 | 23.87 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.63 | 39.60 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.62 | 39.60 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.54 | 39.61 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 524.00 | 39.57 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.35 | 39.62 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 521.82 | 39.74 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 731.89 | 28.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 711.75 | 29.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.81 ms | 1 | 737.71 | 28.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.80 ms | 1 | 740.33 | 28.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 728.02 | 28.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.76 ms | 1 | 751.23 | 27.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 602.58 us | 0 | 3441.19 | 6.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 600.87 us | 0 | 3450.97 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 617.87 us | 0 | 3356.07 | 6.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.77 ms | 3 | 306.24 | 67.71 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 309.21 | 67.06 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 308.97 | 67.11 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.61 ms | 3 | 313.76 | 66.09 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.88 ms | 3 | 263.24 | 78.77 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.85 ms | 3 | 264.07 | 78.52 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.88 ms | 3 | 263.31 | 78.75 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.11 ms | 3 | 255.81 | 81.06 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.88 ms | 3 | 262.99 | 78.85 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.02 ms | 3 | 258.54 | 80.21 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 558.06 us | 0 | 3715.72 | 5.58 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 558.88 us | 0 | 3710.29 | 5.59 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 587.33 us | 0 | 3530.54 | 5.87 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 615.41 us | 0 | 3369.44 | 6.15 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.23 | 18.98 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1094.73 | 18.94 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1098.53 | 18.88 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1098.83 | 18.87 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.33 | 19.02 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.39 | 19.07 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 630.38 us | 0 | 3289.43 | 6.30 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 652.72 us | 0 | 3176.86 | 6.53 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 632.38 us | 0 | 3279.06 | 6.32 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 697.08 us | 0 | 2974.69 | 6.97 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1052.54 | 19.70 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1048.14 | 19.78 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1054.70 | 19.66 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1052.41 | 19.70 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.01 | 19.82 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1045.45 | 19.83 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 668.98 | 31.00 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.08 ms | 1 | 673.40 | 30.79 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.08 ms | 1 | 672.53 | 30.83 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.18 ms | 1 | 651.30 | 31.84 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 466.70 | 44.43 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 465.52 | 44.54 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.28 | 45.15 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.95 | 45.18 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.49 | 45.03 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 464.03 | 44.69 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.84 ms | 3 | 303.31 | 68.36 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.21 | 69.77 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.45 | 70.42 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.29 | 69.75 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.02 ms | 5 | 172.46 | 120.24 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.00 ms | 5 | 172.73 | 120.05 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.04 ms | 5 | 172.22 | 120.40 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.12 | 117.74 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.95 ms | 5 | 173.59 | 119.45 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.57 | 117.43 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.11 ms | 2 | 339.61 | 61.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 5.69 ms | 2 | 364.39 | 56.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 5.75 ms | 2 | 360.49 | 57.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 773.06 us | 0 | 2682.34 | 7.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 797.20 us | 0 | 2601.11 | 7.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 785.45 us | 0 | 2640.03 | 7.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 831.87 us | 0 | 2492.71 | 8.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.91 ms | 3 | 300.05 | 69.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.93 ms | 3 | 299.11 | 69.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.84 | 69.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 296.93 | 69.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.38 ms | 4 | 247.43 | 83.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.55 | 69.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 601.02 us | 0 | 3450.16 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 625.10 us | 0 | 3317.22 | 6.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 601.62 us | 0 | 3446.71 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.29 ms | 0 | 1603.33 | 12.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.26 ms | 0 | 1647.46 | 12.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.26 ms | 0 | 1651.51 | 12.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1077.25 | 19.25 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1057.48 | 19.61 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1082.61 | 19.15 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.53 | 19.12 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1088.61 | 19.05 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.58 | 19.21 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.70 | 19.10 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.66 | 19.10 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1083.60 | 19.14 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.72 | 19.19 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.65 | 19.17 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1067.35 | 19.43 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.51 | 19.10 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1024.56 | 20.24 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1076.84 | 19.26 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.38 | 19.19 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.63 | 19.21 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.58 | 19.21 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1050.42 | 19.74 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.18 | 19.04 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 16.87 ms | 8 | 122.95 | 168.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 16.71 ms | 8 | 124.12 | 167.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 16.85 ms | 8 | 123.09 | 168.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 3.99 ms | 1 | 519.75 | 39.90 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 3.98 ms | 1 | 521.09 | 39.79 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 3.99 ms | 1 | 520.07 | 39.87 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.00 ms | 1 | 518.68 | 39.98 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 3.99 ms | 1 | 519.88 | 39.89 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.01 ms | 1 | 516.91 | 40.11 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.06 ms | 1 | 510.64 | 40.61 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.04 ms | 1 | 513.20 | 40.41 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.39 ms | 3 | 280.51 | 73.92 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.46 | 73.41 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 282.98 | 73.28 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.36 ms | 3 | 281.69 | 73.61 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.26 ms | 3 | 285.80 | 72.55 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.27 ms | 3 | 285.14 | 72.72 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.30 ms | 3 | 284.00 | 73.01 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.35 | 73.70 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.40 ms | 3 | 280.37 | 73.96 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.45 ms | 3 | 278.44 | 74.47 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.38 ms | 3 | 281.03 | 73.79 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.28 ms | 3 | 285.00 | 72.76 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1232.53 | 16.82 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1255.25 | 16.52 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1247.38 | 16.62 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 373.77 us | 0 | 5547.77 | 3.74 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 726.79 | 28.53 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 721.36 | 28.75 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 723.98 | 28.64 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.88 ms | 1 | 721.16 | 28.75 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 726.50 | 28.54 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.97 ms | 1 | 697.01 | 29.75 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 586.30 us | 0 | 3536.74 | 5.86 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 584.04 us | 0 | 3550.42 | 5.84 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 583.27 us | 0 | 3555.10 | 5.83 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 626.45 us | 0 | 3310.06 | 6.26 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1034.58 | 20.04 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1042.51 | 19.89 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.07 | 19.82 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.26 | 19.82 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1053.63 | 19.68 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1065.49 | 19.46 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 876.11 | 23.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.69 | 23.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 880.58 | 23.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 867.09 | 23.91 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.17 | 39.64 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.65 | 40.21 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.94 | 39.80 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 517.15 | 40.10 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.22 | 40.01 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.64 | 39.90 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 12.09 ms | 5 | 171.53 | 120.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 12.12 ms | 5 | 171.07 | 121.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 12.21 ms | 5 | 169.83 | 122.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.26 ms | 5 | 169.20 | 122.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.43 ms | 4 | 246.09 | 84.26 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.41 ms | 4 | 246.63 | 84.08 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.77 | 84.37 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.43 ms | 4 | 246.12 | 84.25 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.71 ms | 4 | 238.10 | 87.09 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.39 ms | 4 | 247.30 | 83.85 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.29 ms | 3 | 284.59 | 72.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.31 ms | 3 | 283.72 | 73.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.34 ms | 3 | 282.39 | 73.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.30 ms | 3 | 284.11 | 72.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.93 ms | 3 | 299.15 | 69.32 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.09 | 70.03 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.68 | 70.37 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 298.03 | 69.58 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.34 | 70.21 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 294.21 | 70.48 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.01 ms | 3 | 258.93 | 80.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.85 ms | 3 | 264.19 | 78.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.98 ms | 3 | 259.86 | 79.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.90 ms | 3 | 262.48 | 79.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.62 | 70.14 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.16 | 70.02 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.37 | 70.20 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.39 | 70.20 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.52 | 70.65 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.84 | 70.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.55 ms | 4 | 242.65 | 85.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.61 ms | 4 | 240.91 | 86.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.52 ms | 4 | 243.45 | 85.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.52 ms | 4 | 243.35 | 85.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.24 ms | 4 | 224.43 | 92.40 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.12 ms | 4 | 227.49 | 91.15 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.15 ms | 4 | 226.52 | 91.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.06 ms | 4 | 228.84 | 90.62 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.08 ms | 4 | 228.26 | 90.84 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.09 ms | 4 | 228.20 | 90.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 12.12 ms | 5 | 171.04 | 121.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 12.00 ms | 5 | 172.83 | 119.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 11.93 ms | 5 | 173.86 | 119.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.96 ms | 5 | 173.32 | 119.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.50 ms | 6 | 165.83 | 125.04 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.47 ms | 6 | 166.27 | 124.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.67 ms | 6 | 163.68 | 126.69 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.58 ms | 6 | 164.89 | 125.75 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.57 ms | 6 | 164.97 | 125.70 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.81 ms | 6 | 161.83 | 128.13 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.33 ms | 1 | 889.39 | 23.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.33 ms | 1 | 888.43 | 23.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.26 | 23.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 837.76 | 24.75 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.87 | 40.99 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.03 | 39.72 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.45 | 39.69 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.62 | 39.75 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 517.79 | 40.05 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 517.47 | 40.07 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.23 ms | 4 | 224.68 | 92.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.23 ms | 4 | 224.78 | 92.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 9.12 ms | 4 | 227.43 | 91.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.79 ms | 1 | 742.44 | 27.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.81 ms | 1 | 736.74 | 28.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.77 ms | 1 | 747.83 | 27.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 615.97 us | 0 | 3366.38 | 6.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 617.96 us | 0 | 3355.55 | 6.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 601.43 us | 0 | 3447.79 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.72 ms | 3 | 308.77 | 67.16 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.12 | 69.79 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.72 ms | 3 | 308.64 | 67.18 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.62 ms | 3 | 313.40 | 66.16 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.16 ms | 3 | 254.00 | 81.64 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.88 ms | 3 | 263.06 | 78.83 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.93 ms | 3 | 261.34 | 79.34 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.94 ms | 3 | 261.29 | 79.36 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.92 ms | 3 | 261.89 | 79.18 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.95 ms | 3 | 260.86 | 79.49 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 606.65 us | 0 | 3418.10 | 6.07 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 607.14 us | 0 | 3415.34 | 6.07 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 600.79 us | 0 | 3451.48 | 6.01 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 663.16 us | 0 | 3126.83 | 6.63 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1039.87 | 19.94 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1076.79 | 19.26 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1023.56 | 20.26 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1073.57 | 19.31 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1045.11 | 19.84 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1040.56 | 19.93 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 677.65 us | 0 | 3060.00 | 6.78 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 674.91 us | 0 | 3072.41 | 6.75 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 660.52 us | 0 | 3139.36 | 6.61 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 718.43 us | 0 | 2886.31 | 7.18 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1005.91 | 20.61 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1000.85 | 20.72 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 996.74 | 20.80 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 997.57 | 20.79 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 ms | 0 | 1018.36 | 20.36 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 ms | 0 | 1018.19 | 20.37 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 668.54 | 31.02 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.16 ms | 1 | 655.73 | 31.62 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.12 ms | 1 | 664.24 | 31.22 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.25 ms | 1 | 638.04 | 32.50 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.56 ms | 2 | 454.80 | 45.59 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 464.08 | 44.68 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.73 | 44.62 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.72 ms | 2 | 439.35 | 47.20 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.63 ms | 2 | 448.07 | 46.28 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.57 ms | 2 | 453.53 | 45.72 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.94 ms | 3 | 298.79 | 69.40 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.23 ms | 3 | 287.00 | 72.25 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.93 ms | 3 | 299.13 | 69.32 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.07 ms | 3 | 293.15 | 70.73 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.05 ms | 5 | 172.14 | 120.46 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.98 ms | 5 | 173.13 | 119.77 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.69 | 117.36 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.89 ms | 5 | 174.47 | 118.85 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.98 ms | 5 | 173.03 | 119.84 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.67 | 117.37 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 20.29 ms | 9 | 102.18 | 202.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 20.29 ms | 9 | 102.18 | 202.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 20.17 ms | 9 | 102.78 | 201.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 773.04 us | 0 | 2682.40 | 7.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 783.49 us | 0 | 2646.63 | 7.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 776.20 us | 0 | 2671.48 | 7.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 814.00 us | 0 | 2547.43 | 8.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.10 | 69.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.61 | 69.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.53 | 69.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 296.97 | 69.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.79 | 69.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.50 ms | 3 | 319.24 | 64.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 599.83 us | 0 | 3457.00 | 6.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 604.52 us | 0 | 3430.15 | 6.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 600.65 us | 0 | 3452.23 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1545.40 | 13.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1543.40 | 13.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1550.76 | 13.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1083.50 | 19.14 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1088.63 | 19.05 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.99 | 19.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.06 | 19.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1060.21 | 19.56 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1023.36 | 20.26 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.34 | 19.07 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1033.91 | 20.06 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1083.90 | 19.13 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1032.31 | 20.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.98 | 19.01 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.31 | 19.11 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.07 | 19.02 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1075.94 | 19.27 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.04 | 19.01 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.32 | 19.00 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1073.78 | 19.31 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.86 | 19.20 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.62 | 18.98 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1082.45 | 19.16 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 24.48 ms | 11 | 84.71 | 244.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 24.72 ms | 11 | 83.87 | 247.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 24.54 ms | 11 | 84.51 | 245.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.06 ms | 1 | 510.21 | 40.64 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.19 ms | 2 | 494.47 | 41.94 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.01 ms | 1 | 517.04 | 40.11 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 3.97 ms | 1 | 522.72 | 39.67 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.01 ms | 1 | 517.59 | 40.06 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 3.97 ms | 1 | 522.59 | 39.68 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.99 ms | 1 | 519.35 | 39.93 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.98 ms | 1 | 520.94 | 39.81 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.57 ms | 3 | 273.83 | 75.73 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.35 ms | 3 | 282.30 | 73.45 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.37 | 73.70 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.56 | 73.39 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.39 | 73.43 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.28 ms | 3 | 285.02 | 72.75 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.26 ms | 3 | 285.49 | 72.63 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 283.08 | 73.25 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.38 ms | 3 | 280.80 | 73.85 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.32 | 73.45 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.29 ms | 3 | 284.51 | 72.88 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 282.73 | 73.34 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1197.23 | 17.32 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.11 | 16.47 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1229.18 | 16.87 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 372.64 us | 0 | 5564.59 | 3.73 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 714.02 | 29.04 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 721.59 | 28.74 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 729.20 | 28.44 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 728.95 | 28.45 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 726.44 | 28.54 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.92 ms | 1 | 710.39 | 29.19 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 580.91 us | 0 | 3569.57 | 5.81 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 582.43 us | 0 | 3560.26 | 5.82 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 603.28 us | 0 | 3437.21 | 6.03 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 607.97 us | 0 | 3410.71 | 6.08 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.42 | 19.09 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.04 | 18.97 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1038.54 | 19.97 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1029.82 | 20.14 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1100.90 | 18.84 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.75 | 19.19 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 887.04 | 23.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 886.01 | 23.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 883.25 | 23.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 869.21 | 23.86 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.91 | 39.81 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 517.46 | 40.07 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 517.25 | 40.09 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 520.30 | 39.85 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 511.02 | 40.58 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.01 | 40.34 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.33 ms | 2 | 478.37 | 43.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.33 ms | 2 | 478.78 | 43.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.32 ms | 2 | 479.64 | 43.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.34 ms | 2 | 478.14 | 43.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.47 | 48.85 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 425.81 | 48.70 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 427.07 | 48.55 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.97 ms | 2 | 417.62 | 49.65 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 418.33 | 49.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.87 | 48.46 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.27 ms | 3 | 285.22 | 72.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.24 ms | 3 | 286.39 | 72.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.36 ms | 3 | 281.84 | 73.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.18 | 72.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.40 | 69.72 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.30 | 69.51 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.40 | 69.49 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.67 | 69.90 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.28 | 70.22 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.09 ms | 3 | 292.67 | 70.85 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.96 ms | 3 | 260.38 | 79.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.91 ms | 3 | 262.01 | 79.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.87 ms | 3 | 263.35 | 78.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.84 ms | 3 | 264.55 | 78.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.28 ms | 3 | 284.91 | 72.78 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 298.05 | 69.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.20 ms | 3 | 288.14 | 71.97 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.68 | 69.89 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.20 ms | 3 | 288.09 | 71.98 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.28 | 69.99 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.15 ms | 4 | 226.52 | 91.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.66 ms | 4 | 239.36 | 86.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.52 ms | 4 | 243.42 | 85.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.47 ms | 4 | 244.83 | 84.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.06 ms | 4 | 228.92 | 90.58 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.07 ms | 4 | 228.55 | 90.73 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.13 ms | 4 | 227.12 | 91.30 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.10 ms | 4 | 227.92 | 90.98 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.10 ms | 4 | 227.88 | 90.99 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.20 ms | 4 | 225.29 | 92.04 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.41 ms | 4 | 246.70 | 84.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.42 ms | 4 | 246.30 | 84.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.42 ms | 4 | 246.26 | 84.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.64 ms | 4 | 240.02 | 86.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.21 ms | 4 | 203.15 | 102.07 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.11 ms | 4 | 205.07 | 101.12 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.03 ms | 4 | 206.67 | 100.33 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.05 ms | 4 | 206.26 | 100.53 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.06 ms | 4 | 206.22 | 100.55 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.09 ms | 4 | 205.50 | 100.90 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.36 ms | 1 | 878.19 | 23.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 886.56 | 23.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 860.21 | 24.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 870.40 | 23.82 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 517.81 | 40.05 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 517.94 | 40.04 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.35 | 40.47 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.83 | 39.59 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.06 | 40.03 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.77 | 39.89 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.62 ms | 1 | 790.33 | 26.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 786.08 | 26.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.67 ms | 1 | 775.92 | 26.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.65 ms | 1 | 781.20 | 26.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.77 ms | 1 | 749.19 | 27.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 778.15 | 26.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 601.79 us | 0 | 3445.74 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 622.22 us | 0 | 3332.57 | 6.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 628.43 us | 0 | 3299.66 | 6.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.69 ms | 3 | 309.76 | 66.94 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.74 ms | 3 | 307.86 | 67.35 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 308.95 | 67.12 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.65 ms | 3 | 311.89 | 66.48 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.95 ms | 3 | 260.98 | 79.45 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.94 ms | 3 | 261.26 | 79.37 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.95 ms | 3 | 260.70 | 79.54 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.97 ms | 3 | 260.19 | 79.69 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.99 ms | 3 | 259.66 | 79.86 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.90 ms | 3 | 262.35 | 79.04 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 576.05 us | 0 | 3599.68 | 5.76 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 559.23 us | 0 | 3707.94 | 5.59 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 558.85 us | 0 | 3710.49 | 5.59 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 630.66 us | 0 | 3288.00 | 6.31 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.02 | 18.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.80 | 18.91 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.84 | 19.08 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1082.81 | 19.15 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.57 | 19.10 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1066.24 | 19.45 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 640.77 us | 0 | 3236.10 | 6.41 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 640.05 us | 0 | 3239.74 | 6.40 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 634.43 us | 0 | 3268.46 | 6.34 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 690.83 us | 0 | 3001.61 | 6.91 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1038.83 | 19.96 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1048.06 | 19.79 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1050.47 | 19.74 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.29 | 19.82 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1035.87 | 20.02 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1029.26 | 20.15 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.08 ms | 1 | 672.47 | 30.84 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.08 ms | 1 | 672.79 | 30.82 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 671.83 | 30.86 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.17 ms | 1 | 654.79 | 31.67 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 466.12 | 44.49 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.81 | 45.10 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.53 | 44.64 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 465.00 | 44.59 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 463.29 | 44.76 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.51 | 44.93 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.84 ms | 3 | 302.94 | 68.45 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.88 ms | 3 | 301.46 | 68.79 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.96 | 69.59 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.55 | 70.64 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.03 ms | 5 | 172.32 | 120.33 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.00 ms | 5 | 172.79 | 120.01 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.83 | 117.27 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.28 | 118.30 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.25 ms | 5 | 169.33 | 122.46 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.75 ms | 5 | 176.42 | 117.54 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1443.96 | 14.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.45 ms | 0 | 1425.50 | 14.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1451.36 | 14.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 796.91 us | 0 | 2602.04 | 7.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 784.58 us | 0 | 2642.94 | 7.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 821.18 us | 0 | 2525.13 | 8.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 794.78 us | 0 | 2609.02 | 7.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.94 ms | 3 | 298.64 | 69.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.94 ms | 3 | 298.89 | 69.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.10 ms | 3 | 291.87 | 71.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.87 | 70.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.66 ms | 3 | 270.67 | 76.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.08 ms | 3 | 293.00 | 70.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 603.65 us | 0 | 3435.09 | 6.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 615.91 us | 0 | 3366.71 | 6.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 600.57 us | 0 | 3452.74 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1728.98 | 11.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1730.36 | 11.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.21 ms | 0 | 1719.28 | 12.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1078.40 | 19.23 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1055.43 | 19.65 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.96 | 19.11 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.08 | 19.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.37 | 19.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.30 | 19.11 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1037.21 | 19.99 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1058.53 | 19.59 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1088.77 | 19.05 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1076.64 | 19.26 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.31 | 19.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.09 | 19.06 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1073.66 | 19.31 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.33 | 19.11 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1077.62 | 19.24 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.08 | 19.06 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1088.79 | 19.04 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.76 | 19.01 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.51 | 19.07 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.08 | 19.11 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.78 ms | 1 | 548.98 | 37.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.39 ms | 1 | 611.26 | 33.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.35 ms | 1 | 618.21 | 33.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 3.97 ms | 1 | 522.38 | 39.69 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 3.98 ms | 1 | 520.51 | 39.84 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 3.98 ms | 1 | 521.08 | 39.79 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 3.98 ms | 1 | 521.50 | 39.76 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 3.99 ms | 1 | 520.06 | 39.87 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.04 ms | 1 | 513.40 | 40.39 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.98 ms | 1 | 520.64 | 39.83 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.99 ms | 1 | 519.81 | 39.89 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.59 | 73.38 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.47 | 73.41 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.35 ms | 3 | 281.96 | 73.54 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.36 ms | 3 | 281.78 | 73.59 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.28 ms | 3 | 284.81 | 72.81 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 282.89 | 73.30 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.25 ms | 3 | 285.87 | 72.54 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 282.91 | 73.30 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.48 ms | 3 | 277.22 | 74.80 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.42 | 73.68 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.43 ms | 3 | 278.92 | 74.34 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 283.03 | 73.26 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1245.50 | 16.65 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1228.63 | 16.88 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1250.09 | 16.59 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 370.71 us | 0 | 5593.53 | 3.71 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 727.38 | 28.51 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 707.63 | 29.30 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.92 ms | 1 | 711.34 | 29.15 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 713.81 | 29.05 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 726.44 | 28.54 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 726.75 | 28.53 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 558.20 us | 0 | 3714.78 | 5.58 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 560.41 us | 0 | 3700.17 | 5.60 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 561.84 us | 0 | 3690.73 | 5.62 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 611.68 us | 0 | 3390.02 | 6.12 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1065.88 | 19.45 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.65 | 19.03 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1062.07 | 19.52 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.39 | 19.03 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1040.98 | 19.92 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.52 | 19.81 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 881.48 | 23.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.80 | 23.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 875.76 | 23.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 859.62 | 24.12 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.65 | 40.37 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.05 | 40.90 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.36 | 40.24 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.64 | 40.77 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.61 | 40.22 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.49 | 40.62 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 481.56 | 43.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 472.58 | 43.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.37 ms | 2 | 475.05 | 43.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.43 ms | 2 | 468.02 | 44.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.43 | 48.86 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.73 | 48.25 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.07 | 48.21 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.64 | 48.26 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.02 | 48.45 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.66 | 48.37 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.50 ms | 3 | 276.33 | 75.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.34 ms | 3 | 282.32 | 73.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.31 ms | 3 | 283.55 | 73.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.33 ms | 3 | 282.94 | 73.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.80 | 69.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.64 | 69.67 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.66 | 70.61 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 295.17 | 70.25 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.71 | 69.65 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 296.87 | 69.85 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.94 ms | 3 | 261.00 | 79.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.92 ms | 3 | 261.97 | 79.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.84 ms | 3 | 264.42 | 78.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.85 ms | 3 | 264.09 | 78.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.24 | 69.76 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 294.23 | 70.47 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 294.98 | 70.30 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.57 | 69.68 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.15 ms | 3 | 289.96 | 71.51 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.40 | 69.96 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.47 ms | 4 | 244.76 | 84.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.47 ms | 4 | 244.96 | 84.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.48 | 84.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.55 ms | 4 | 242.48 | 85.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.17 ms | 4 | 226.11 | 91.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.08 ms | 4 | 228.43 | 90.78 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.09 ms | 4 | 228.08 | 90.91 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.09 ms | 4 | 228.16 | 90.88 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.14 ms | 4 | 226.82 | 91.42 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.30 ms | 4 | 222.91 | 93.02 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.49 ms | 4 | 244.38 | 84.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.30 ms | 4 | 249.98 | 82.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.37 ms | 4 | 247.68 | 83.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.33 ms | 4 | 249.08 | 83.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.99 ms | 4 | 207.50 | 99.93 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.99 ms | 4 | 207.65 | 99.86 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.08 ms | 4 | 205.67 | 100.82 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.06 ms | 4 | 206.10 | 100.61 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.05 ms | 4 | 206.26 | 100.53 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.01 ms | 4 | 207.18 | 100.09 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 884.85 | 23.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 887.47 | 23.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 882.86 | 23.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 853.08 | 24.31 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.07 | 39.80 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.20 | 40.25 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.88 | 40.35 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.69 | 40.29 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.80 | 39.66 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.83 | 39.89 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.65 ms | 1 | 781.84 | 26.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.61 ms | 1 | 793.62 | 26.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.62 ms | 1 | 792.82 | 26.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.65 ms | 1 | 782.91 | 26.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 779.79 | 26.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.67 ms | 1 | 776.65 | 26.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 601.41 us | 0 | 3447.90 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 609.07 us | 0 | 3404.54 | 6.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 600.13 us | 0 | 3455.27 | 6.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.70 ms | 3 | 309.55 | 66.99 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.70 ms | 3 | 309.46 | 67.01 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.74 ms | 3 | 307.51 | 67.43 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.59 ms | 3 | 314.51 | 65.93 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.93 ms | 3 | 261.49 | 79.30 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.97 ms | 3 | 260.15 | 79.71 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.61 ms | 4 | 240.73 | 86.14 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.95 ms | 3 | 260.82 | 79.50 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.95 ms | 3 | 260.87 | 79.49 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.94 ms | 3 | 261.00 | 79.45 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 578.12 us | 0 | 3586.79 | 5.78 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 574.70 us | 0 | 3608.14 | 5.75 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 556.59 us | 0 | 3725.52 | 5.57 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 600.31 us | 0 | 3454.23 | 6.00 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1068.55 | 19.41 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.67 | 19.17 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.00 | 19.06 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.46 | 19.17 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.22 | 19.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.83 | 19.17 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 629.99 us | 0 | 3291.49 | 6.30 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 630.36 us | 0 | 3289.57 | 6.30 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 630.75 us | 0 | 3287.54 | 6.31 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 715.29 us | 0 | 2898.97 | 7.15 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1022.61 | 20.28 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1037.52 | 19.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.64 | 19.81 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1039.98 | 19.94 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1038.19 | 19.97 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1039.78 | 19.94 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.16 ms | 1 | 655.86 | 31.62 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.15 ms | 1 | 657.88 | 31.52 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.08 ms | 1 | 672.17 | 30.85 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.19 ms | 1 | 650.23 | 31.89 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.26 | 45.45 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.71 | 44.72 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.95 | 44.69 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.45 | 45.03 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 461.26 | 44.96 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.51 | 45.13 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.94 ms | 3 | 298.94 | 69.37 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.73 | 69.65 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.85 ms | 3 | 302.62 | 68.52 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 294.97 | 70.30 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.03 ms | 5 | 172.42 | 120.26 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.01 ms | 5 | 172.60 | 120.14 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.89 ms | 5 | 174.43 | 118.88 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.98 | 117.17 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.93 ms | 5 | 173.82 | 119.29 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.80 ms | 5 | 175.67 | 118.04 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.43 ms | 2 | 467.95 | 44.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.89 | 44.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.76 | 45.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 807.14 us | 0 | 2569.07 | 8.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 776.66 us | 0 | 2669.89 | 7.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 802.21 us | 0 | 2584.86 | 8.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 830.18 us | 0 | 2497.77 | 8.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.20 | 70.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 296.95 | 69.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.90 ms | 3 | 300.48 | 69.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.93 ms | 3 | 299.13 | 69.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.26 ms | 3 | 250.96 | 82.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.93 ms | 3 | 299.14 | 69.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 601.44 us | 0 | 3447.75 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 611.22 us | 0 | 3392.58 | 6.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 599.73 us | 0 | 3457.54 | 6.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.07 ms | 0 | 1001.26 | 20.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.10 ms | 1 | 989.14 | 20.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.11 ms | 1 | 983.16 | 21.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1053.38 | 19.69 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.62 | 19.81 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1071.94 | 19.34 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1053.93 | 19.67 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.89 | 19.01 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.73 | 19.19 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1069.80 | 19.38 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.25 | 18.98 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1044.78 | 19.85 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 996.31 | 20.81 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.16 | 18.97 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.56 | 19.10 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1071.64 | 19.35 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1094.01 | 18.95 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.16 | 19.00 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.91 | 18.97 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.39 | 19.12 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.50 | 19.07 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.03 | 19.02 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.02 | 18.97 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.35 ms | 1 | 619.06 | 33.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.43 ms | 1 | 604.73 | 34.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.36 ms | 1 | 617.49 | 33.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 4.00 ms | 1 | 518.02 | 40.03 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.00 ms | 1 | 518.24 | 40.01 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.00 ms | 1 | 518.84 | 39.97 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 4.00 ms | 1 | 518.39 | 40.00 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.00 ms | 1 | 518.64 | 39.98 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 3.99 ms | 1 | 520.18 | 39.86 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.03 ms | 1 | 514.99 | 40.27 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.98 ms | 1 | 520.40 | 39.85 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.51 ms | 3 | 275.97 | 75.14 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.42 ms | 3 | 279.51 | 74.19 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.45 ms | 3 | 278.16 | 74.55 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.62 ms | 3 | 272.29 | 76.15 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.29 ms | 3 | 284.49 | 72.89 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.52 ms | 3 | 275.75 | 75.20 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.44 ms | 3 | 278.79 | 74.38 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.56 ms | 3 | 274.18 | 75.63 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.36 ms | 3 | 281.80 | 73.58 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.43 ms | 3 | 279.01 | 74.32 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.53 ms | 3 | 275.34 | 75.31 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.48 | 73.67 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1239.74 | 16.73 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1244.12 | 16.67 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1249.45 | 16.60 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 380.43 us | 0 | 5450.66 | 3.80 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.88 ms | 1 | 719.78 | 28.81 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 730.63 | 28.38 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 730.91 | 28.37 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 727.18 | 28.52 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 731.77 | 28.34 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 731.58 | 28.34 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 556.90 us | 0 | 3723.48 | 5.57 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 555.36 us | 0 | 3733.79 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 556.25 us | 0 | 3727.85 | 5.56 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 593.55 us | 0 | 3493.54 | 5.94 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1037.44 | 19.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1035.27 | 20.03 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.28 | 18.98 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.43 | 19.00 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.18 | 19.00 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.13 | 19.22 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 882.46 | 23.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 886.16 | 23.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.29 | 23.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 870.53 | 23.82 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.58 | 39.60 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.12 | 40.02 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 524.53 | 39.53 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.82 | 39.59 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.44 | 40.23 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.00 | 39.72 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 467.12 | 44.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.34 ms | 2 | 477.35 | 43.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.38 ms | 2 | 473.70 | 43.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.36 ms | 2 | 475.40 | 43.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 424.69 | 48.83 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.37 | 48.52 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.29 | 48.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.68 | 49.29 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.31 | 48.64 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.11 | 48.21 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.44 | 72.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.14 | 72.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.28 ms | 3 | 284.76 | 72.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.38 ms | 3 | 280.90 | 73.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.56 | 70.40 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.12 | 69.79 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.20 | 69.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 294.79 | 70.34 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.73 | 70.59 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.15 ms | 3 | 289.97 | 71.51 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.89 ms | 3 | 262.75 | 78.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.96 ms | 3 | 260.37 | 79.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.92 ms | 3 | 261.81 | 79.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.92 ms | 3 | 261.76 | 79.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 295.08 | 70.27 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.66 | 69.66 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.49 | 70.41 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.33 | 69.74 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.61 ms | 3 | 272.64 | 76.06 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.12 ms | 3 | 291.10 | 71.23 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.44 | 84.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.52 ms | 4 | 243.31 | 85.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.34 | 84.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.47 ms | 4 | 244.75 | 84.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.32 ms | 4 | 222.42 | 93.23 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.09 ms | 4 | 228.12 | 90.90 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.25 ms | 4 | 224.11 | 92.53 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.16 ms | 4 | 226.40 | 91.59 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.09 ms | 4 | 228.01 | 90.94 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.10 ms | 4 | 227.83 | 91.02 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.98 ms | 3 | 259.86 | 79.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.11 ms | 3 | 255.81 | 81.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.98 ms | 3 | 259.87 | 79.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.97 ms | 3 | 260.12 | 79.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.68 ms | 4 | 214.17 | 96.82 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.64 ms | 4 | 214.99 | 96.45 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.59 ms | 4 | 216.13 | 95.94 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.86 ms | 4 | 210.32 | 98.59 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.97 ms | 4 | 208.00 | 99.69 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.79 ms | 4 | 211.79 | 97.91 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.33 ms | 1 | 889.48 | 23.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 887.69 | 23.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 883.72 | 23.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 870.45 | 23.82 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.46 | 39.69 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.76 | 39.67 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.54 | 39.68 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.96 | 39.80 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.22 | 39.94 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.48 | 40.78 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.70 ms | 1 | 767.05 | 27.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.75 ms | 1 | 752.79 | 27.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 785.54 | 26.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.65 ms | 1 | 782.77 | 26.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.71 ms | 1 | 765.48 | 27.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.69 ms | 1 | 772.03 | 26.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 601.82 us | 0 | 3445.53 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 601.51 us | 0 | 3447.30 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 608.71 us | 0 | 3406.54 | 6.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.77 ms | 3 | 306.28 | 67.70 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.92 ms | 3 | 299.85 | 69.16 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.78 ms | 3 | 306.00 | 67.76 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.66 ms | 3 | 311.35 | 66.60 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.97 ms | 3 | 260.32 | 79.66 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.94 ms | 3 | 261.27 | 79.37 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.87 ms | 3 | 263.58 | 78.67 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.91 ms | 3 | 262.15 | 79.10 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.93 ms | 3 | 261.48 | 79.30 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.89 ms | 3 | 262.68 | 78.94 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 555.61 us | 0 | 3732.13 | 5.56 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 574.47 us | 0 | 3609.57 | 5.74 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 560.10 us | 0 | 3702.22 | 5.60 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 616.64 us | 0 | 3362.75 | 6.17 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.15 | 19.07 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.32 | 19.07 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1074.29 | 19.30 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.45 | 18.96 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.47 | 19.10 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.12 | 19.22 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 630.11 us | 0 | 3290.85 | 6.30 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 631.06 us | 0 | 3285.89 | 6.31 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 634.25 us | 0 | 3269.38 | 6.34 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 674.97 us | 0 | 3072.12 | 6.75 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1021.41 | 20.30 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1033.29 | 20.07 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1010.11 | 20.53 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1038.75 | 19.96 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1037.57 | 19.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1033.73 | 20.06 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.11 ms | 1 | 666.40 | 31.12 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.12 ms | 1 | 664.13 | 31.22 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 668.43 | 31.02 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.19 ms | 1 | 650.53 | 31.88 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 465.27 | 44.57 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.43 | 44.84 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.62 ms | 2 | 448.40 | 46.24 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 457.04 | 45.37 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.55 ms | 2 | 455.38 | 45.54 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.56 ms | 2 | 454.93 | 45.58 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.85 ms | 3 | 302.72 | 68.50 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.84 ms | 3 | 303.23 | 68.38 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.92 ms | 3 | 299.47 | 69.24 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.52 | 70.41 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.29 ms | 5 | 168.72 | 122.90 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.15 ms | 5 | 170.64 | 121.52 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.75 ms | 5 | 176.54 | 117.46 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.31 | 116.95 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.31 ms | 5 | 168.49 | 123.07 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.80 ms | 5 | 175.72 | 118.01 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 470.64 | 44.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 481.34 | 43.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.33 ms | 2 | 478.70 | 43.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 855.13 us | 0 | 2424.88 | 8.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 781.90 us | 0 | 2651.99 | 7.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 827.12 us | 0 | 2507.02 | 8.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 818.13 us | 0 | 2534.56 | 8.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.98 | 69.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.28 ms | 3 | 284.99 | 72.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.52 | 68.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.51 ms | 3 | 318.56 | 65.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.53 | 69.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.21 ms | 3 | 252.61 | 82.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 600.66 us | 0 | 3452.22 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 601.02 us | 0 | 3450.12 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 652.26 us | 0 | 3179.11 | 6.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.18 ms | 0 | 1752.15 | 11.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.26 ms | 0 | 1646.25 | 12.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.30 ms | 0 | 1599.90 | 12.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.36 | 19.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.42 | 19.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1076.57 | 19.26 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.95 | 19.11 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1041.10 | 19.92 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.84 | 19.03 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1044.00 | 19.86 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1095.52 | 18.93 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1083.69 | 19.13 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.52 | 18.96 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1079.43 | 19.21 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1077.79 | 19.24 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.89 | 19.08 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.37 | 19.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1078.81 | 19.22 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1071.86 | 19.35 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1083.61 | 19.14 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1078.47 | 19.23 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.59 | 19.12 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.82 | 19.19 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.83 ms | 2 | 355.80 | 58.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 5.83 ms | 2 | 355.56 | 58.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 5.89 ms | 2 | 351.79 | 58.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 3.99 ms | 1 | 519.41 | 39.92 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 4.03 ms | 1 | 514.62 | 40.29 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 3.98 ms | 1 | 521.53 | 39.76 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 3.99 ms | 1 | 519.60 | 39.91 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.02 ms | 1 | 515.24 | 40.25 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.05 ms | 1 | 511.78 | 40.52 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.06 ms | 1 | 510.63 | 40.61 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.06 ms | 1 | 510.26 | 40.64 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.39 ms | 3 | 280.47 | 73.93 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.41 ms | 3 | 279.88 | 74.09 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.38 ms | 3 | 281.14 | 73.76 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 282.84 | 73.31 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.28 ms | 3 | 284.67 | 72.84 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.30 ms | 3 | 284.12 | 72.98 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.32 ms | 3 | 283.44 | 73.16 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.63 ms | 3 | 271.60 | 76.35 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.45 ms | 3 | 278.23 | 74.53 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.32 | 73.71 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.34 ms | 3 | 282.47 | 73.41 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.36 ms | 3 | 281.73 | 73.60 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1251.63 | 16.57 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1209.61 | 17.14 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1249.55 | 16.59 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 375.22 us | 0 | 5526.39 | 3.75 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 732.13 | 28.32 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 730.57 | 28.38 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 731.22 | 28.36 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 730.21 | 28.40 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 728.78 | 28.45 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 731.55 | 28.35 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 568.25 us | 0 | 3649.12 | 5.68 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 555.97 us | 0 | 3729.72 | 5.56 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 556.75 us | 0 | 3724.45 | 5.57 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 598.33 us | 0 | 3465.68 | 5.98 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.91 | 18.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.57 | 19.10 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.72 | 19.08 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.28 | 19.00 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.00 | 18.97 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.78 | 19.08 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.20 | 23.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.47 | 23.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 874.08 | 23.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 867.14 | 23.91 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.02 | 39.80 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.53 | 39.84 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.30 | 40.01 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 516.68 | 40.13 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.85 | 39.81 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.81 | 40.28 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.30 ms | 2 | 481.79 | 43.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.27 ms | 2 | 485.36 | 42.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.29 ms | 2 | 483.46 | 42.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.32 ms | 2 | 479.49 | 43.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.25 | 49.11 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 428.94 | 48.34 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 422.85 | 49.04 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 421.90 | 49.15 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.92 ms | 2 | 421.36 | 49.21 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.05 | 49.13 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.36 ms | 3 | 281.70 | 73.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.33 ms | 3 | 282.92 | 73.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.14 | 73.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.23 ms | 3 | 286.70 | 72.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.65 | 70.14 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 298.08 | 69.56 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 298.02 | 69.58 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.56 | 70.64 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.39 | 70.20 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.29 | 69.75 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.88 ms | 3 | 263.30 | 78.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.94 ms | 3 | 261.11 | 79.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.94 ms | 3 | 261.16 | 79.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.89 ms | 3 | 262.74 | 78.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.08 | 70.04 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.91 | 70.08 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 294.27 | 70.47 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.29 | 69.98 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.10 | 69.79 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.14 ms | 3 | 290.24 | 71.44 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.49 ms | 4 | 244.25 | 84.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.46 ms | 4 | 245.06 | 84.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.47 ms | 4 | 244.95 | 84.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 243.90 | 85.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.17 ms | 4 | 226.11 | 91.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.16 ms | 4 | 226.37 | 91.60 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.23 ms | 4 | 224.75 | 92.26 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.68 ms | 4 | 214.23 | 96.79 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.17 ms | 4 | 226.09 | 91.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.21 ms | 4 | 225.24 | 92.06 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.52 ms | 4 | 243.27 | 85.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.40 ms | 4 | 246.79 | 84.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.62 ms | 4 | 240.42 | 86.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.41 ms | 4 | 246.52 | 84.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.09 ms | 4 | 205.57 | 100.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.11 ms | 4 | 205.19 | 101.06 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.35 ms | 4 | 200.43 | 103.46 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.17 ms | 4 | 203.96 | 101.67 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.04 ms | 4 | 206.60 | 100.37 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.07 ms | 4 | 205.90 | 100.71 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 884.21 | 23.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.04 | 23.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 886.10 | 23.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 865.58 | 23.96 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.45 | 39.84 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.75 | 39.90 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.09 | 39.72 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.76 | 40.20 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.62 | 39.98 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.79 | 39.89 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 787.18 | 26.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 785.35 | 26.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 775.05 | 26.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 59.38 us | 0 | 34920.26 | 593.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 37.09 us | 0 | 55910.27 | 370.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 28.15 us | 0 | 73672.99 | 281.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 622.91 us | 0 | 3328.90 | 6.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 600.41 us | 0 | 3453.64 | 6.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 628.52 us | 0 | 3299.17 | 6.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.75 ms | 3 | 307.22 | 67.50 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.68 ms | 3 | 310.21 | 66.84 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.79 ms | 3 | 305.59 | 67.85 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.60 ms | 3 | 314.09 | 66.02 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.87 ms | 3 | 263.53 | 78.68 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.94 ms | 3 | 261.10 | 79.42 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.91 ms | 3 | 262.30 | 79.05 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.87 ms | 3 | 263.41 | 78.72 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.02 ms | 3 | 258.66 | 80.17 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.92 ms | 3 | 261.78 | 79.21 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 560.02 us | 0 | 3702.71 | 5.60 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 558.67 us | 0 | 3711.69 | 5.59 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 560.30 us | 0 | 3700.89 | 5.60 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 605.96 us | 0 | 3422.01 | 6.06 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.14 | 19.00 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.19 | 19.11 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1078.91 | 19.22 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1069.37 | 19.39 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.57 | 19.08 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1083.80 | 19.13 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 660.95 us | 0 | 3137.30 | 6.61 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 664.23 us | 0 | 3121.81 | 6.64 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 631.04 us | 0 | 3286.02 | 6.31 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 709.43 us | 0 | 2922.89 | 7.09 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1050.12 | 19.75 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.89 | 19.81 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1027.25 | 20.19 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.45 | 19.82 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1041.96 | 19.90 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1022.16 | 20.29 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 670.39 | 30.93 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 671.94 | 30.86 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.11 ms | 1 | 667.65 | 31.06 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.16 ms | 1 | 655.92 | 31.61 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.57 | 44.83 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 465.33 | 44.56 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.60 | 44.63 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.65 | 45.01 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.51 | 44.83 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.62 | 44.73 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.92 ms | 3 | 299.80 | 69.17 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.20 | 69.54 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.87 ms | 3 | 301.75 | 68.72 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.74 | 70.59 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.98 ms | 5 | 173.15 | 119.76 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.98 ms | 5 | 173.04 | 119.83 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.82 ms | 5 | 175.41 | 118.22 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.13 | 117.06 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.02 ms | 5 | 172.46 | 120.24 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.89 ms | 5 | 174.43 | 118.88 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.59 ms | 1 | 577.14 | 35.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.60 ms | 1 | 575.37 | 36.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 573.73 | 36.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 782.50 us | 0 | 2649.98 | 7.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 780.44 us | 0 | 2656.96 | 7.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 817.22 us | 0 | 2537.39 | 8.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 798.90 us | 0 | 2595.58 | 7.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.33 | 69.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.50 | 69.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.79 | 70.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.92 ms | 3 | 299.63 | 69.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.26 ms | 3 | 251.06 | 82.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.93 ms | 3 | 299.35 | 69.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 601.80 us | 0 | 3445.65 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 602.73 us | 0 | 3440.33 | 6.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 600.83 us | 0 | 3451.20 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1682.65 | 12.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.24 ms | 0 | 1674.24 | 12.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.18 ms | 0 | 1757.09 | 11.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.39 | 19.10 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1073.28 | 19.32 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1058.64 | 19.59 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1058.09 | 19.60 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.99 | 18.95 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1082.98 | 19.15 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1058.12 | 19.60 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.96 | 18.99 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.49 | 19.02 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.22 | 19.07 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.37 | 19.05 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.29 | 19.02 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1074.15 | 19.30 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1077.32 | 19.25 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.18 | 19.11 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.25 | 19.04 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1082.98 | 19.15 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.28 | 19.05 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.69 | 19.08 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1084.71 | 19.12 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.35 ms | 1 | 618.11 | 33.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.34 ms | 1 | 620.15 | 33.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.36 ms | 1 | 618.04 | 33.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 10 | 3.98 ms | 1 | 520.71 | 39.82 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 10 | 3.98 ms | 1 | 520.83 | 39.81 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 10 | 4.07 ms | 1 | 508.90 | 40.75 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 10 | 3.98 ms | 1 | 520.53 | 39.84 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 10 | 4.07 ms | 1 | 509.64 | 40.69 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 10 | 4.10 ms | 1 | 505.38 | 41.03 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 3.98 ms | 1 | 520.47 | 39.84 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 4.01 ms | 1 | 516.61 | 40.14 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.26 | 73.73 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.17 | 73.75 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.31 ms | 3 | 283.69 | 73.09 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.37 ms | 3 | 281.29 | 73.72 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.33 ms | 3 | 282.88 | 73.30 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.25 ms | 3 | 286.02 | 72.50 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.26 ms | 3 | 285.81 | 72.55 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.28 ms | 3 | 284.80 | 72.81 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.40 ms | 3 | 280.27 | 73.99 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.42 ms | 3 | 279.34 | 74.23 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.41 ms | 3 | 279.98 | 74.06 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 10 | 7.31 ms | 3 | 283.56 | 73.13 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1247.79 | 16.62 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1225.47 | 16.92 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1250.46 | 16.58 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 369.83 us | 0 | 5606.89 | 3.70 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.84 ms | 1 | 730.30 | 28.39 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 716.03 | 28.96 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 708.00 | 29.29 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.92 ms | 1 | 709.64 | 29.22 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.85 ms | 1 | 728.67 | 28.46 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 725.02 | 28.60 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 562.66 us | 0 | 3685.32 | 5.63 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 555.07 us | 0 | 3735.76 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 555.57 us | 0 | 3732.42 | 5.56 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 598.90 us | 0 | 3462.34 | 5.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1065.99 | 19.45 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1072.32 | 19.34 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.99 | 19.06 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1092.69 | 18.98 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.98 | 18.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1048.51 | 19.78 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 886.09 | 23.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.36 ms | 1 | 877.52 | 23.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 886.79 | 23.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 853.59 | 24.29 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.70 | 40.37 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 508.98 | 40.74 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.36 | 40.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.92 | 40.19 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.07 | 40.81 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 511.36 | 40.55 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.29 ms | 2 | 483.89 | 42.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.37 ms | 2 | 474.46 | 43.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.29 ms | 2 | 483.63 | 42.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.28 ms | 2 | 484.65 | 42.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 425.78 | 48.70 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.16 | 48.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.34 | 48.87 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.19 | 49.00 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.25 | 48.42 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.46 | 48.40 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.06 | 75.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.24 ms | 3 | 286.33 | 72.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.24 ms | 3 | 286.25 | 72.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.28 ms | 3 | 284.82 | 72.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.18 | 69.54 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.79 | 69.63 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 294.18 | 70.49 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.05 ms | 3 | 294.31 | 70.46 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.97 ms | 3 | 297.35 | 69.74 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.57 | 70.39 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.95 ms | 3 | 260.91 | 79.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.93 ms | 3 | 261.54 | 79.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.88 ms | 3 | 263.30 | 78.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.84 ms | 3 | 264.41 | 78.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.16 ms | 3 | 289.72 | 71.57 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.27 | 69.76 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 296.99 | 69.82 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.85 | 69.85 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 294.87 | 70.32 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.78 | 70.11 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.54 ms | 4 | 242.75 | 85.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 9.18 ms | 4 | 225.79 | 91.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.80 ms | 4 | 235.69 | 87.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.61 ms | 4 | 240.79 | 86.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.09 ms | 4 | 228.12 | 90.90 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.35 ms | 4 | 221.76 | 93.51 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.16 ms | 4 | 226.34 | 91.61 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.11 ms | 4 | 227.60 | 91.11 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.08 ms | 4 | 228.28 | 90.84 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.19 ms | 4 | 225.57 | 91.93 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.77 ms | 4 | 236.34 | 87.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.83 ms | 4 | 234.80 | 88.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.95 ms | 4 | 231.67 | 89.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.72 ms | 4 | 237.67 | 87.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.42 ms | 5 | 198.92 | 104.24 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.22 ms | 4 | 202.96 | 102.17 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.21 ms | 4 | 203.06 | 102.12 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.29 ms | 4 | 201.55 | 102.88 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.20 ms | 4 | 203.28 | 102.01 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.23 ms | 4 | 202.65 | 102.33 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 885.89 | 23.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 886.83 | 23.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 887.95 | 23.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 871.35 | 23.80 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.74 | 39.97 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.33 | 40.40 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.00 | 40.50 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 511.13 | 40.57 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.19 | 40.48 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 511.63 | 40.53 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 774.63 | 26.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 787.64 | 26.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 788.37 | 26.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 774.38 | 26.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 780.56 | 26.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 778.55 | 26.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 602.29 us | 0 | 3442.87 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 10 | 612.20 us | 0 | 3387.13 | 6.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 602.05 us | 0 | 3444.25 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.76 ms | 3 | 306.70 | 67.61 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.94 ms | 3 | 298.88 | 69.38 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.85 ms | 3 | 302.92 | 68.45 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 308.92 | 67.12 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.23 ms | 3 | 251.97 | 82.30 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.13 ms | 3 | 255.17 | 81.26 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.89 ms | 3 | 262.76 | 78.92 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.98 ms | 3 | 259.73 | 79.84 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.13 ms | 3 | 255.11 | 81.28 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.09 ms | 3 | 256.23 | 80.93 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 555.29 us | 0 | 3734.23 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 10 | 554.80 us | 0 | 3737.53 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 555.03 us | 0 | 3736.04 | 5.55 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 617.61 us | 0 | 3357.44 | 6.18 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.86 | 19.10 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1090.63 | 19.01 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1095.64 | 18.93 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.69 | 18.91 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.53 | 19.17 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1054.52 | 19.66 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 10 | 638.27 us | 0 | 3248.80 | 6.38 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 10 | 639.14 us | 0 | 3244.34 | 6.39 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 646.94 us | 0 | 3205.24 | 6.47 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 690.21 us | 0 | 3004.30 | 6.90 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1052.63 | 19.70 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1037.25 | 19.99 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1044.89 | 19.85 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1047.92 | 19.79 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1035.23 | 20.03 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1012.71 | 20.48 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 669.81 | 30.96 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 670.18 | 30.94 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 669.69 | 30.96 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.22 ms | 1 | 643.65 | 32.22 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 458.04 | 45.27 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.82 | 45.39 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.47 | 45.33 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.66 | 44.72 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.87 | 44.90 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.58 ms | 2 | 452.79 | 45.80 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.85 ms | 3 | 302.66 | 68.51 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 10 | 6.89 ms | 3 | 300.92 | 68.91 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 6.85 ms | 3 | 302.87 | 68.46 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.10 | 70.03 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.97 ms | 5 | 173.30 | 119.65 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.05 ms | 5 | 172.10 | 120.49 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.14 | 117.73 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.07 ms | 5 | 171.84 | 120.67 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.98 ms | 5 | 173.08 | 119.80 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.95 ms | 5 | 173.48 | 119.53 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.09 ms | 2 | 407.03 | 50.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 10 | 5.01 ms | 2 | 413.82 | 50.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.34 | 49.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 774.77 us | 0 | 2676.42 | 7.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 785.13 us | 0 | 2641.10 | 7.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 776.58 us | 0 | 2670.16 | 7.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 838.48 us | 0 | 2473.06 | 8.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.54 | 70.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.21 ms | 3 | 287.55 | 72.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.60 ms | 3 | 314.00 | 66.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.56 ms | 3 | 316.15 | 65.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.03 ms | 3 | 295.16 | 70.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.60 ms | 3 | 314.16 | 66.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 605.75 us | 0 | 3423.22 | 6.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 10 | 604.78 us | 0 | 3428.70 | 6.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 605.80 us | 0 | 3422.90 | 6.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1460.27 | 14.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1462.26 | 14.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1460.43 | 14.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1077.88 | 19.24 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1086.02 | 19.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1078.53 | 19.23 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.37 | 19.03 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1067.44 | 19.43 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1069.45 | 19.39 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1094.07 | 18.95 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.14 | 19.07 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1094.00 | 18.95 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1052.17 | 19.71 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1095.05 | 18.94 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1095.36 | 18.93 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1095.38 | 18.93 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1081.56 | 19.17 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1088.38 | 19.05 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1096.93 | 18.90 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 ms | 0 | 1099.02 | 18.87 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1094.15 | 18.95 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1076.10 | 19.27 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.96 ms | 0 | 1059.78 | 19.57 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.74 | 40.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.61 | 40.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.49 | 40.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
