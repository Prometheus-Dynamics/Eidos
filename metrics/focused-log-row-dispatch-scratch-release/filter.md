# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 20 | 7.04 ms | 3 | 294.70 | 140.73 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 20 | 7.02 ms | 3 | 295.54 | 140.32 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 6.97 ms | 3 | 297.33 | 139.48 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 7.13 ms | 3 | 290.64 | 142.69 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 12.75 ms | 6 | 162.61 | 255.04 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 12.68 ms | 6 | 163.49 | 253.67 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.86 ms | 5 | 174.80 | 237.26 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.96 ms | 5 | 173.31 | 239.29 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 12.75 ms | 6 | 162.61 | 255.04 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.84 ms | 5 | 175.16 | 236.76 ms | 28.12 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
