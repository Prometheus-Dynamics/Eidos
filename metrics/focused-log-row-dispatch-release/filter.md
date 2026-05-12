# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 1920x1080 | 30 | 7.47 ms | 3 | 277.51 | 224.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 1920x1080 | 30 | 7.37 ms | 3 | 281.49 | 220.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 7.32 ms | 3 | 283.30 | 219.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 7.45 ms | 3 | 278.23 | 223.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.31 ms | 6 | 155.81 | 399.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.07 ms | 6 | 158.70 | 392.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 12.63 ms | 6 | 164.23 | 378.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 12.48 ms | 6 | 166.12 | 374.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.23 ms | 6 | 156.77 | 396.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 12.03 ms | 5 | 172.30 | 361.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
