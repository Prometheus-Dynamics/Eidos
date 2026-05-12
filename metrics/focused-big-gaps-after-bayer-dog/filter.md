# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 30 | 271.81 us | 0 | 7628.94 | 8.15 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 30 | 287.07 us | 0 | 7223.25 | 8.61 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 276.95 us | 0 | 7487.25 | 8.31 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 325.81 us | 0 | 6364.48 | 9.77 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.83 ms | 1 | 733.52 | 84.81 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.87 ms | 1 | 722.60 | 86.09 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.91 ms | 1 | 713.74 | 87.16 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.86 ms | 1 | 724.02 | 85.92 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.88 ms | 1 | 720.92 | 86.29 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.84 ms | 1 | 729.28 | 85.30 ms | 1.88 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 30 | 5.16 ms | 2 | 401.64 | 154.88 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 30 | 5.18 ms | 2 | 400.54 | 155.31 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 5.11 ms | 2 | 405.42 | 153.44 ms | 3.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 5.33 ms | 2 | 388.96 | 159.93 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 6.71 ms | 3 | 309.04 | 201.29 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 6.58 ms | 3 | 315.05 | 197.45 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 6.72 ms | 3 | 308.71 | 201.51 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 6.54 ms | 3 | 316.93 | 196.29 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 6.65 ms | 3 | 311.63 | 199.62 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 6.65 ms | 3 | 311.83 | 199.50 ms | 8.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 30 | 790.95 us | 0 | 2621.66 | 23.73 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 30 | 792.84 us | 0 | 2615.41 | 23.79 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 779.01 us | 0 | 2661.85 | 23.37 ms | 30.07 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 936.57 us | 0 | 2214.03 | 28.10 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.36 ms | 1 | 878.32 | 70.83 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.33 ms | 1 | 891.05 | 69.81 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.34 ms | 1 | 886.68 | 70.16 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.33 ms | 1 | 891.79 | 69.76 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.40 ms | 1 | 862.83 | 72.10 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.51 ms | 1 | 827.56 | 75.17 ms | 39.48 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 30 | 1.93 ms | 0 | 1071.87 | 58.04 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 30 | 1.93 ms | 0 | 1075.51 | 57.84 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 1.95 ms | 0 | 1061.80 | 58.59 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.93 ms | 0 | 1077.09 | 57.76 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.94 ms | 0 | 1067.98 | 58.25 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.95 ms | 0 | 1064.55 | 58.44 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.99 ms | 0 | 1042.93 | 59.65 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.96 ms | 0 | 1058.84 | 58.75 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.03 ms | 0 | 1019.92 | 60.99 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.98 ms | 0 | 1049.79 | 59.26 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 30 | 1.95 ms | 0 | 1065.45 | 58.39 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 30 | 1.95 ms | 0 | 1062.15 | 58.57 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 1.97 ms | 0 | 1052.84 | 59.09 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.93 ms | 0 | 1072.04 | 58.03 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.93 ms | 0 | 1074.23 | 57.91 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.94 ms | 0 | 1067.13 | 58.29 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.97 ms | 0 | 1053.44 | 59.05 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.98 ms | 0 | 1048.66 | 59.32 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.97 ms | 0 | 1053.90 | 59.03 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.96 ms | 0 | 1058.67 | 58.76 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
