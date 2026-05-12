# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 30 | 1.98 ms | 0 | 1045.95 | 59.47 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 30 | 1.93 ms | 0 | 1075.66 | 57.83 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 1.92 ms | 0 | 1082.60 | 57.46 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.92 ms | 0 | 1079.18 | 57.64 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.94 ms | 0 | 1068.49 | 58.22 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.92 ms | 0 | 1078.52 | 57.68 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.97 ms | 0 | 1051.61 | 59.15 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.92 ms | 0 | 1077.20 | 57.75 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.96 ms | 0 | 1057.02 | 58.85 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.02 ms | 0 | 1025.77 | 60.65 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 30 | 1.93 ms | 0 | 1074.26 | 57.91 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 30 | 1.92 ms | 0 | 1078.20 | 57.70 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 1.94 ms | 0 | 1068.18 | 58.24 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.95 ms | 0 | 1061.76 | 58.59 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.98 ms | 0 | 1049.45 | 59.28 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.99 ms | 0 | 1044.22 | 59.57 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.00 ms | 0 | 1038.37 | 59.91 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.00 ms | 0 | 1034.47 | 60.14 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 1.97 ms | 0 | 1052.11 | 59.13 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 2.00 ms | 0 | 1036.15 | 60.04 ms | 75.25 KiB | 0.04 | 0 B | 0 B | 0 | 0 | 0 | no |
