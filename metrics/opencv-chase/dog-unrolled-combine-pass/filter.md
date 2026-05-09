# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 20 | 6.10 ms | 2 | 340.09 | 121.94 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 20 | 6.08 ms | 2 | 341.05 | 121.60 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 6.08 ms | 2 | 341.11 | 121.58 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 7.00 ms | 3 | 296.43 | 139.91 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 23.21 ms | 11 | 89.35 | 464.15 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 22.98 ms | 11 | 90.24 | 459.57 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 22.96 ms | 11 | 90.29 | 459.30 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 23.02 ms | 11 | 90.08 | 460.39 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 23.28 ms | 11 | 89.07 | 465.63 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 23.13 ms | 11 | 89.64 | 462.65 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
