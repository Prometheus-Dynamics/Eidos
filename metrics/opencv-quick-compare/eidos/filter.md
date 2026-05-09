# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 3 | 99.47 ms | 47 | 20.85 | 298.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 3 | 99.77 ms | 48 | 20.78 | 299.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 100.55 ms | 48 | 20.62 | 301.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 104.44 ms | 50 | 19.86 | 313.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 586.59 ms | 282 | 3.54 | 1759.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 596.34 ms | 287 | 3.48 | 1789.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 585.59 ms | 282 | 3.54 | 1756.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 583.91 ms | 281 | 3.55 | 1751.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 588.61 ms | 283 | 3.52 | 1765.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 586.64 ms | 282 | 3.53 | 1759.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 3 | 140.00 ms | 67 | 14.81 | 420.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 3 | 139.45 ms | 67 | 14.87 | 418.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 139.44 ms | 67 | 14.87 | 418.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 142.19 ms | 68 | 14.58 | 426.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 646.86 ms | 311 | 3.21 | 1940.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 650.07 ms | 313 | 3.19 | 1950.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 648.62 ms | 312 | 3.20 | 1945.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 649.17 ms | 313 | 3.19 | 1947.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 647.53 ms | 312 | 3.20 | 1942.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 647.70 ms | 312 | 3.20 | 1943.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 3 | 762.36 ms | 367 | 2.72 | 2287.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 3 | 763.16 ms | 368 | 2.72 | 2289.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 767.48 ms | 370 | 2.70 | 2302.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 759.70 ms | 366 | 2.73 | 2279.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1239.80 ms | 597 | 1.67 | 3719.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1236.71 ms | 596 | 1.68 | 3710.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1230.07 ms | 593 | 1.69 | 3690.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1233.23 ms | 594 | 1.68 | 3699.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1232.15 ms | 594 | 1.68 | 3696.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1229.95 ms | 593 | 1.69 | 3689.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1282.18 ms | 618 | 1.62 | 3846.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 3 | 1284.58 ms | 619 | 1.61 | 3853.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 1287.40 ms | 620 | 1.61 | 3862.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1299.41 ms | 626 | 1.60 | 3898.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1922.98 ms | 927 | 1.08 | 5768.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1916.54 ms | 924 | 1.08 | 5749.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1920.06 ms | 925 | 1.08 | 5760.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1914.85 ms | 923 | 1.08 | 5744.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1904.25 ms | 918 | 1.09 | 5712.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 1909.36 ms | 920 | 1.09 | 5728.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 3 | 99.47 ms | 47 | 20.85 | 298.42 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 3 | 99.20 ms | 47 | 20.90 | 297.60 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 100.10 ms | 48 | 20.72 | 300.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 99.77 ms | 48 | 20.78 | 299.31 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 100.88 ms | 48 | 20.55 | 302.65 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 100.11 ms | 48 | 20.71 | 300.33 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 98.59 ms | 47 | 21.03 | 295.77 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 97.87 ms | 47 | 21.19 | 293.60 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 99.90 ms | 48 | 20.76 | 299.71 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 100.18 ms | 48 | 20.70 | 300.54 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 3 | 99.52 ms | 47 | 20.84 | 298.57 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 3 | 98.53 ms | 47 | 21.05 | 295.59 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 99.43 ms | 47 | 20.85 | 298.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 99.26 ms | 47 | 20.89 | 297.77 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 98.33 ms | 47 | 21.09 | 294.99 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 98.55 ms | 47 | 21.04 | 295.65 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 100.33 ms | 48 | 20.67 | 300.99 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 98.41 ms | 47 | 21.07 | 295.24 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 100.87 ms | 48 | 20.56 | 302.61 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 100.85 ms | 48 | 20.56 | 302.54 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
