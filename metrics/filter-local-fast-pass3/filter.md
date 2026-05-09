# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 3 | 29.82 ms | 14 | 69.53 | 89.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 3 | 29.97 ms | 14 | 69.19 | 89.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 29.85 ms | 14 | 69.47 | 89.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 29.97 ms | 14 | 69.20 | 89.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 76.95 ms | 37 | 26.95 | 230.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 77.97 ms | 37 | 26.60 | 233.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 73.58 ms | 35 | 28.18 | 220.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 74.61 ms | 35 | 27.79 | 223.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 77.79 ms | 37 | 26.66 | 233.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 75.04 ms | 36 | 27.63 | 225.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 3 | 30.25 ms | 14 | 68.55 | 90.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 3 | 30.56 ms | 14 | 67.85 | 91.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 30.42 ms | 14 | 68.17 | 91.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 29.63 ms | 14 | 69.98 | 88.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 77.13 ms | 37 | 26.89 | 231.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 77.78 ms | 37 | 26.66 | 233.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 74.02 ms | 35 | 28.01 | 222.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 74.34 ms | 35 | 27.89 | 223.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 76.61 ms | 36 | 27.07 | 229.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 73.95 ms | 35 | 28.04 | 221.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 3 | 25.96 ms | 12 | 79.88 | 77.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 3 | 26.69 ms | 12 | 77.68 | 80.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 25.99 ms | 12 | 79.78 | 77.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 23.52 ms | 11 | 88.15 | 70.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 73.99 ms | 35 | 28.03 | 221.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 73.64 ms | 35 | 28.16 | 220.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 71.54 ms | 34 | 28.99 | 214.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 71.10 ms | 34 | 29.16 | 213.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 74.43 ms | 35 | 27.86 | 223.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 71.03 ms | 34 | 29.19 | 213.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
