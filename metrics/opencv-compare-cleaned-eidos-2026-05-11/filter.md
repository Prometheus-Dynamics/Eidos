# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 60 | 4.20 ms | 2 | 493.61 | 252.05 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 60 | 4.31 ms | 2 | 481.02 | 258.65 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 60 | 4.13 ms | 1 | 502.06 | 247.81 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 60 | 4.11 ms | 1 | 504.22 | 246.75 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 60 | 4.20 ms | 2 | 493.25 | 252.24 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 60 | 4.20 ms | 2 | 494.25 | 251.73 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 4.27 ms | 2 | 485.76 | 256.13 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 4.18 ms | 2 | 496.27 | 250.70 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.91 ms | 3 | 262.30 | 474.32 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.98 ms | 3 | 259.83 | 478.84 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.97 ms | 3 | 260.19 | 478.17 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.99 ms | 3 | 259.55 | 479.35 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.65 ms | 3 | 270.96 | 459.17 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.64 ms | 3 | 271.25 | 458.68 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.69 ms | 3 | 269.49 | 461.67 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.67 ms | 3 | 270.30 | 460.29 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.91 ms | 3 | 262.11 | 474.66 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.91 ms | 3 | 262.07 | 474.75 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.66 ms | 3 | 270.62 | 459.75 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 7.56 ms | 3 | 274.28 | 453.62 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.69 ms | 0 | 1229.62 | 101.18 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 60 | 1.69 ms | 0 | 1223.67 | 101.67 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 1.69 ms | 0 | 1225.09 | 101.56 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.71 ms | 0 | 1213.83 | 102.50 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.08 ms | 1 | 507.79 | 245.02 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.12 ms | 1 | 503.81 | 246.95 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.13 ms | 1 | 502.58 | 247.56 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.17 ms | 2 | 497.49 | 250.09 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.28 ms | 2 | 483.96 | 257.08 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.16 ms | 2 | 498.77 | 249.45 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 555.25 us | 0 | 3734.53 | 33.32 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 60 | 559.70 us | 0 | 3704.82 | 33.58 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 597.68 us | 0 | 3469.40 | 35.86 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 617.02 us | 0 | 3360.68 | 37.02 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.94 ms | 0 | 1069.75 | 116.30 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.95 ms | 0 | 1061.16 | 117.25 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.97 ms | 0 | 1054.25 | 118.01 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.95 ms | 0 | 1062.86 | 117.06 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.01 ms | 0 | 1032.46 | 120.50 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.05 ms | 0 | 1009.60 | 123.23 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 9.59 ms | 4 | 216.14 | 575.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 60 | 9.52 ms | 4 | 217.80 | 571.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 9.58 ms | 4 | 216.43 | 574.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 9.66 ms | 4 | 214.60 | 579.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.25 ms | 2 | 395.06 | 314.93 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.23 ms | 2 | 396.63 | 313.68 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.24 ms | 2 | 395.54 | 314.55 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.17 ms | 2 | 401.43 | 309.93 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.19 ms | 2 | 399.42 | 311.49 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.20 ms | 2 | 398.97 | 311.84 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 60 | 4.59 ms | 2 | 452.21 | 275.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 60 | 4.41 ms | 2 | 470.63 | 264.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 4.44 ms | 2 | 467.42 | 266.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.55 ms | 2 | 455.96 | 272.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.96 ms | 2 | 418.00 | 297.65 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.91 ms | 2 | 422.75 | 294.30 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.94 ms | 2 | 419.97 | 296.25 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.94 ms | 2 | 419.53 | 296.56 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.14 ms | 2 | 403.29 | 308.50 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.21 ms | 2 | 397.69 | 312.84 ms | 5.62 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 60 | 7.63 ms | 3 | 271.72 | 457.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 60 | 7.43 ms | 3 | 279.27 | 445.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 7.44 ms | 3 | 278.66 | 446.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 7.51 ms | 3 | 276.02 | 450.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 10.82 ms | 5 | 191.63 | 649.24 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 10.85 ms | 5 | 191.19 | 650.74 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 10.02 ms | 4 | 206.89 | 601.37 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 9.91 ms | 4 | 209.21 | 594.69 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 10.98 ms | 5 | 188.80 | 658.97 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 9.92 ms | 4 | 208.99 | 595.31 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 60 | 8.02 ms | 3 | 258.52 | 481.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 60 | 8.19 ms | 3 | 253.26 | 491.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 8.05 ms | 3 | 257.61 | 482.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 8.06 ms | 3 | 257.23 | 483.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 11.23 ms | 5 | 184.61 | 673.94 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 11.16 ms | 5 | 185.80 | 669.63 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 10.48 ms | 5 | 197.82 | 628.92 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 10.35 ms | 4 | 200.32 | 621.08 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 11.21 ms | 5 | 185.03 | 672.39 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 10.31 ms | 4 | 201.13 | 618.59 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 60 | 8.62 ms | 4 | 240.45 | 517.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 60 | 8.62 ms | 4 | 240.52 | 517.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 8.72 ms | 4 | 237.81 | 523.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 8.68 ms | 4 | 238.82 | 520.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 13.20 ms | 6 | 157.11 | 791.90 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 13.16 ms | 6 | 157.62 | 789.35 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.56 ms | 6 | 165.13 | 753.45 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.27 ms | 5 | 168.93 | 736.49 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 13.10 ms | 6 | 158.34 | 785.76 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.43 ms | 5 | 166.87 | 745.59 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 60 | 20.46 ms | 9 | 101.33 | 1227.89 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 60 | 20.47 ms | 9 | 101.32 | 1227.95 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 20.60 ms | 9 | 100.66 | 1236.00 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 20.67 ms | 9 | 100.34 | 1239.92 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 23.13 ms | 11 | 89.63 | 1388.06 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 23.42 ms | 11 | 88.55 | 1405.11 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 22.74 ms | 10 | 91.17 | 1364.59 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 22.57 ms | 10 | 91.87 | 1354.22 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 23.45 ms | 11 | 88.42 | 1407.05 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 22.50 ms | 10 | 92.15 | 1350.16 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 10.38 ms | 5 | 199.84 | 622.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 60 | 10.24 ms | 4 | 202.48 | 614.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 10.13 ms | 4 | 204.73 | 607.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 9.91 ms | 4 | 209.34 | 594.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.21 ms | 2 | 398.09 | 312.53 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.21 ms | 2 | 398.37 | 312.31 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.20 ms | 2 | 398.62 | 312.12 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.20 ms | 2 | 398.93 | 311.88 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.19 ms | 2 | 399.37 | 311.53 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.19 ms | 2 | 399.64 | 311.32 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 60 | 2.81 ms | 1 | 737.52 | 168.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 60 | 2.77 ms | 1 | 747.76 | 166.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 2.78 ms | 1 | 745.20 | 166.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 60 | 2.76 ms | 1 | 751.07 | 165.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 60 | 2.82 ms | 1 | 734.74 | 169.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 2.78 ms | 1 | 745.73 | 166.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 60 | 626.00 us | 0 | 3312.47 | 37.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 60 | 630.87 us | 0 | 3286.87 | 37.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 619.06 us | 0 | 3349.59 | 37.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 12.63 ms | 6 | 164.17 | 757.86 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 60 | 12.54 ms | 6 | 165.41 | 752.17 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 12.51 ms | 6 | 165.70 | 750.87 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.71 ms | 6 | 163.18 | 762.45 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 13.87 ms | 6 | 149.48 | 832.35 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 13.96 ms | 6 | 148.55 | 837.52 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 13.89 ms | 6 | 149.28 | 833.46 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 13.85 ms | 6 | 149.70 | 831.09 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 13.92 ms | 6 | 148.94 | 835.35 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 13.92 ms | 6 | 149.02 | 834.91 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 561.51 us | 0 | 3692.92 | 33.69 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 60 | 564.76 us | 0 | 3671.62 | 33.89 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 566.08 us | 0 | 3663.09 | 33.96 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 604.18 us | 0 | 3432.10 | 36.25 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.94 ms | 0 | 1068.90 | 116.40 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.93 ms | 0 | 1072.34 | 116.02 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.92 ms | 0 | 1080.02 | 115.20 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.93 ms | 0 | 1074.00 | 115.84 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.93 ms | 0 | 1074.18 | 115.82 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.98 ms | 0 | 1048.22 | 118.69 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 60 | 635.50 us | 0 | 3262.93 | 38.13 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 60 | 637.77 us | 0 | 3251.32 | 38.27 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 654.88 us | 0 | 3166.36 | 39.29 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 705.05 us | 0 | 2941.08 | 42.30 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.03 ms | 0 | 1023.29 | 121.58 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.06 ms | 0 | 1007.22 | 123.52 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.01 ms | 0 | 1029.96 | 120.80 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.01 ms | 0 | 1032.56 | 120.49 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.03 ms | 0 | 1023.12 | 121.60 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.02 ms | 0 | 1025.74 | 121.29 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 60 | 3.14 ms | 1 | 660.93 | 188.24 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 60 | 3.15 ms | 1 | 658.48 | 188.95 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 3.14 ms | 1 | 659.96 | 188.52 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.27 ms | 1 | 633.32 | 196.45 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.62 ms | 2 | 448.46 | 277.43 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.71 ms | 2 | 440.65 | 282.35 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.54 ms | 2 | 456.53 | 272.53 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.65 ms | 2 | 445.85 | 279.05 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.60 ms | 2 | 450.94 | 275.91 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.56 ms | 2 | 454.72 | 273.61 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 60 | 7.30 ms | 3 | 284.02 | 438.06 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 60 | 7.20 ms | 3 | 287.96 | 432.06 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 7.26 ms | 3 | 285.47 | 435.83 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 7.46 ms | 3 | 277.96 | 447.60 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.97 ms | 6 | 159.91 | 778.05 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.94 ms | 6 | 160.23 | 776.50 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.16 ms | 5 | 170.53 | 729.59 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.17 ms | 5 | 170.45 | 729.94 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.99 ms | 6 | 159.67 | 779.21 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.37 ms | 5 | 167.67 | 742.02 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 60 | 8.75 ms | 4 | 237.00 | 524.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 60 | 8.74 ms | 4 | 237.27 | 524.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 8.74 ms | 4 | 237.17 | 524.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 60 | 788.36 us | 0 | 2630.26 | 47.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 60 | 781.19 us | 0 | 2654.41 | 46.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 779.77 us | 0 | 2659.23 | 46.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 810.02 us | 0 | 2559.93 | 48.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 7.10 ms | 3 | 291.96 | 426.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 7.11 ms | 3 | 291.46 | 426.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 6.65 ms | 3 | 311.93 | 398.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 6.64 ms | 3 | 312.43 | 398.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 7.55 ms | 3 | 274.77 | 452.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 7.94 ms | 3 | 261.10 | 476.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 1920x1080 | 60 | 620.58 us | 0 | 3341.38 | 37.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 1920x1080 | 60 | 632.45 us | 0 | 3278.66 | 37.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 655.73 us | 0 | 3162.30 | 39.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.64 ms | 0 | 1265.72 | 98.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 60 | 1.67 ms | 0 | 1244.46 | 99.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 1.72 ms | 0 | 1207.51 | 103.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.91 ms | 0 | 1085.45 | 114.62 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 60 | 1.90 ms | 0 | 1090.27 | 114.11 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 2.00 ms | 0 | 1036.79 | 120.00 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.92 ms | 0 | 1080.62 | 115.13 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.90 ms | 0 | 1091.72 | 113.96 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.89 ms | 0 | 1095.28 | 113.59 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.88 ms | 0 | 1102.81 | 112.82 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.90 ms | 0 | 1091.39 | 114.00 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.89 ms | 0 | 1099.34 | 113.17 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.88 ms | 0 | 1103.63 | 112.73 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.89 ms | 0 | 1099.57 | 113.15 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 60 | 1.89 ms | 0 | 1097.16 | 113.40 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 1.88 ms | 0 | 1100.57 | 113.05 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.97 ms | 0 | 1053.78 | 118.07 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.89 ms | 0 | 1098.89 | 113.22 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.93 ms | 0 | 1075.26 | 115.71 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.88 ms | 0 | 1103.11 | 112.79 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.90 ms | 0 | 1091.06 | 114.03 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.91 ms | 0 | 1087.35 | 114.42 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.90 ms | 0 | 1089.15 | 114.23 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 60 | 4.95 ms | 2 | 419.00 | 296.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 60 | 5.02 ms | 2 | 412.71 | 301.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 4.95 ms | 2 | 418.67 | 297.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
