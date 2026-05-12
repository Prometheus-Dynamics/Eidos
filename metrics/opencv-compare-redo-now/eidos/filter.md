# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.71 ms | 0 | 1209.45 | 34.29 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 20 | 1.75 ms | 0 | 1184.27 | 35.02 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 1.71 ms | 0 | 1210.13 | 34.27 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.72 ms | 0 | 1208.29 | 34.32 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.85 ms | 1 | 727.93 | 56.97 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.84 ms | 1 | 729.11 | 56.88 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.87 ms | 1 | 723.42 | 57.33 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.85 ms | 1 | 727.19 | 57.03 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.89 ms | 1 | 717.16 | 57.83 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.86 ms | 1 | 724.91 | 57.21 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 20 | 554.64 us | 0 | 3738.65 | 11.09 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 20 | 558.36 us | 0 | 3713.73 | 11.17 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 552.24 us | 0 | 3754.92 | 11.04 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 612.94 us | 0 | 3383.03 | 12.26 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.04 ms | 0 | 1014.41 | 40.88 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.92 ms | 0 | 1078.71 | 38.45 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.99 ms | 0 | 1041.36 | 39.82 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.95 ms | 0 | 1061.63 | 39.06 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.97 ms | 0 | 1050.16 | 39.49 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.09 ms | 1 | 991.98 | 41.81 ms | 11.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 20 | 12.43 ms | 5 | 166.76 | 248.69 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 20 | 12.31 ms | 5 | 168.45 | 246.20 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 12.43 ms | 5 | 166.77 | 248.68 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 12.38 ms | 5 | 167.43 | 247.69 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 13.74 ms | 6 | 150.88 | 274.86 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 13.73 ms | 6 | 151.05 | 274.57 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 13.67 ms | 6 | 151.74 | 273.32 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 13.68 ms | 6 | 151.58 | 273.59 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 14.78 ms | 7 | 140.28 | 295.63 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 14.87 ms | 7 | 139.49 | 297.32 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.69 ms | 1 | 561.40 | 73.87 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 20 | 3.89 ms | 1 | 533.70 | 77.71 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 3.68 ms | 1 | 563.84 | 73.55 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.78 ms | 1 | 548.69 | 75.58 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.18 ms | 2 | 400.04 | 103.67 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.09 ms | 2 | 407.47 | 101.78 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.14 ms | 2 | 403.73 | 102.72 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.13 ms | 2 | 404.00 | 102.65 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.07 ms | 2 | 408.65 | 101.49 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.08 ms | 2 | 408.32 | 101.57 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.12 ms | 1 | 664.45 | 62.42 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 20 | 3.12 ms | 1 | 665.25 | 62.34 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 3.15 ms | 1 | 659.03 | 62.93 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.20 ms | 1 | 647.11 | 64.09 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.13 ms | 1 | 662.22 | 62.63 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.17 ms | 1 | 654.02 | 63.41 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.11 ms | 1 | 666.01 | 62.27 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.20 ms | 1 | 648.73 | 63.93 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.18 ms | 1 | 651.32 | 63.67 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.21 ms | 1 | 645.68 | 64.23 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.11 ms | 1 | 666.05 | 62.27 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 20 | 3.12 ms | 1 | 665.31 | 62.33 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 3.12 ms | 1 | 664.16 | 62.44 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.17 ms | 1 | 655.11 | 63.31 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.10 ms | 1 | 669.08 | 61.98 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.30 ms | 1 | 627.80 | 66.06 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.11 ms | 1 | 667.58 | 62.12 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.11 ms | 1 | 667.01 | 62.18 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.17 ms | 1 | 654.90 | 63.33 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.11 ms | 1 | 666.75 | 62.20 ms | 86.50 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
