# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 160 | 2.99 ms | 1 | 694.01 | 478.05 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 160 | 3.03 ms | 1 | 684.38 | 484.79 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 160 | 2.97 ms | 1 | 699.20 | 474.51 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 2.97 ms | 1 | 698.70 | 474.85 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 2.95 ms | 1 | 702.92 | 471.99 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 2.95 ms | 1 | 703.81 | 471.40 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 2.94 ms | 1 | 706.40 | 469.67 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 2.97 ms | 1 | 698.25 | 475.16 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 3.01 ms | 1 | 690.00 | 480.84 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 3.22 ms | 1 | 643.97 | 515.20 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 160 | 2.98 ms | 1 | 695.60 | 476.96 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 160 | 2.98 ms | 1 | 694.70 | 477.58 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 160 | 2.94 ms | 1 | 704.81 | 470.73 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 2.95 ms | 1 | 703.52 | 471.59 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 3.05 ms | 1 | 679.62 | 488.18 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 2.94 ms | 1 | 705.73 | 470.12 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 2.96 ms | 1 | 699.40 | 474.37 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 2.93 ms | 1 | 708.29 | 468.42 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 2.93 ms | 1 | 708.43 | 468.33 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 160 | 2.95 ms | 1 | 703.64 | 471.52 ms | 12.25 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
