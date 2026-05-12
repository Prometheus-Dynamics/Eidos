# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 30 | 4.22 ms | 2 | 491.86 | 126.48 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 30 | 4.21 ms | 2 | 492.38 | 126.34 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 4.25 ms | 2 | 487.45 | 127.62 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.19 ms | 2 | 495.20 | 125.62 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.14 ms | 1 | 500.75 | 124.23 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.17 ms | 2 | 497.12 | 125.14 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.18 ms | 2 | 496.56 | 125.28 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.20 ms | 2 | 493.64 | 126.02 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.14 ms | 1 | 500.79 | 124.22 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.16 ms | 2 | 498.84 | 124.71 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 30 | 4.23 ms | 2 | 490.08 | 126.93 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 30 | 4.20 ms | 2 | 493.68 | 126.01 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 4.15 ms | 2 | 499.59 | 124.52 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.15 ms | 2 | 499.61 | 124.51 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.19 ms | 2 | 494.48 | 125.80 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.18 ms | 2 | 496.45 | 125.30 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.19 ms | 2 | 494.97 | 125.68 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.18 ms | 2 | 495.77 | 125.48 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.18 ms | 2 | 496.45 | 125.31 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.18 ms | 2 | 495.82 | 125.46 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
