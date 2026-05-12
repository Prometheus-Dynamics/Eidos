# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 30 | 4.08 ms | 1 | 507.79 | 122.51 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 30 | 4.08 ms | 1 | 508.15 | 122.42 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 4.17 ms | 2 | 496.75 | 125.23 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.13 ms | 1 | 501.91 | 123.94 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.18 ms | 2 | 496.34 | 125.33 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.09 ms | 1 | 507.32 | 122.62 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.10 ms | 1 | 505.90 | 122.97 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.07 ms | 1 | 509.05 | 122.20 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.05 ms | 1 | 511.43 | 121.64 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.05 ms | 1 | 512.34 | 121.42 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 30 | 3.93 ms | 1 | 527.10 | 118.02 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 30 | 4.03 ms | 1 | 514.66 | 120.87 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 3.92 ms | 1 | 528.51 | 117.71 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 3.92 ms | 1 | 528.72 | 117.66 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 3.96 ms | 1 | 523.38 | 118.86 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.00 ms | 1 | 518.93 | 119.88 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.04 ms | 1 | 513.34 | 121.18 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 3.91 ms | 1 | 529.78 | 117.42 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 3.99 ms | 1 | 519.86 | 119.66 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 4.09 ms | 1 | 507.30 | 122.63 ms | 22.50 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
