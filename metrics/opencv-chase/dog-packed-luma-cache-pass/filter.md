# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 1920x1080 | 20 | 6.54 ms | 3 | 317.23 | 130.73 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 1920x1080 | 20 | 6.54 ms | 3 | 317.05 | 130.80 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 6.48 ms | 3 | 320.16 | 129.54 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 7.35 ms | 3 | 281.98 | 147.07 ms | 60.07 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 8.19 ms | 3 | 253.19 | 163.80 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 8.19 ms | 3 | 253.12 | 163.85 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 8.22 ms | 3 | 252.28 | 164.39 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 8.19 ms | 3 | 253.18 | 163.80 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 8.20 ms | 3 | 252.77 | 164.07 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 8.18 ms | 3 | 253.59 | 163.54 ms | 69.48 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
