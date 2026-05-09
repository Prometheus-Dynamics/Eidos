# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 3 | 284.22 ms | 137 | 7.30 | 852.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 3 | 279.80 ms | 134 | 7.41 | 839.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 276.11 ms | 133 | 7.51 | 828.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 274.11 ms | 132 | 7.56 | 822.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2201.23 ms | 1061 | 0.94 | 6603.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2215.77 ms | 1068 | 0.94 | 6647.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2224.66 ms | 1072 | 0.93 | 6673.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2216.45 ms | 1068 | 0.94 | 6649.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2229.93 ms | 1075 | 0.93 | 6689.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2223.89 ms | 1072 | 0.93 | 6671.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 3 | 202.57 ms | 97 | 10.24 | 607.72 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 3 | 202.12 ms | 97 | 10.26 | 606.37 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 203.32 ms | 98 | 10.20 | 609.95 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 204.10 ms | 98 | 10.16 | 612.30 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 200.18 ms | 96 | 10.36 | 600.54 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 202.62 ms | 97 | 10.23 | 607.85 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 202.68 ms | 97 | 10.23 | 608.05 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 200.92 ms | 96 | 10.32 | 602.77 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 203.98 ms | 98 | 10.17 | 611.95 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 204.09 ms | 98 | 10.16 | 612.28 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 3 | 205.13 ms | 98 | 10.11 | 615.40 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 3 | 200.67 ms | 96 | 10.33 | 602.00 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 202.00 ms | 97 | 10.27 | 606.01 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 201.71 ms | 97 | 10.28 | 605.14 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 200.69 ms | 96 | 10.33 | 602.08 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 202.93 ms | 97 | 10.22 | 608.78 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 200.98 ms | 96 | 10.32 | 602.95 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 201.10 ms | 96 | 10.31 | 603.30 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 202.63 ms | 97 | 10.23 | 607.88 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 202.48 ms | 97 | 10.24 | 607.45 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
