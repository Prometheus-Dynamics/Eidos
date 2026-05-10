# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 20 | 6.43 ms | 3 | 322.47 | 128.61 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 20 | 6.27 ms | 3 | 330.90 | 125.33 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 6.19 ms | 2 | 334.75 | 123.89 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.49 ms | 2 | 377.98 | 109.72 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 8.01 ms | 3 | 258.84 | 160.22 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 7.96 ms | 3 | 260.66 | 159.11 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 7.89 ms | 3 | 262.69 | 157.88 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 7.90 ms | 3 | 262.36 | 158.07 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 7.97 ms | 3 | 260.16 | 159.41 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 7.92 ms | 3 | 261.86 | 158.37 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 20 | 5.54 ms | 2 | 374.61 | 110.71 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 20 | 5.54 ms | 2 | 374.50 | 110.74 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 5.72 ms | 2 | 362.54 | 114.39 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.65 ms | 2 | 367.01 | 113.00 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.64 ms | 2 | 367.84 | 112.75 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.69 ms | 2 | 364.52 | 113.77 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.88 ms | 2 | 352.46 | 117.66 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.64 ms | 2 | 367.75 | 112.77 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.71 ms | 2 | 363.10 | 114.22 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.56 ms | 2 | 372.75 | 111.26 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 20 | 5.53 ms | 2 | 374.97 | 110.60 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 20 | 5.60 ms | 2 | 370.24 | 112.01 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 5.77 ms | 2 | 359.38 | 115.40 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.75 ms | 2 | 360.77 | 114.96 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.75 ms | 2 | 360.53 | 115.03 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.61 ms | 2 | 369.52 | 112.23 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.64 ms | 2 | 367.46 | 112.86 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.81 ms | 2 | 356.76 | 116.25 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.52 ms | 2 | 375.58 | 110.42 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.53 ms | 2 | 375.24 | 110.52 ms | 2.06 MiB | 1.04 | 0 B | 0 B | 0 | 0 | 0 | no |
