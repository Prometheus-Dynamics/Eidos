# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 3 | 31.02 ms | 14 | 66.85 | 93.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 3 | 30.67 ms | 14 | 67.61 | 92.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 30.40 ms | 14 | 68.21 | 91.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 30.74 ms | 14 | 67.45 | 92.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 179.20 ms | 86 | 11.57 | 537.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 176.59 ms | 85 | 11.74 | 529.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 170.97 ms | 82 | 12.13 | 512.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 170.83 ms | 82 | 12.14 | 512.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 178.16 ms | 85 | 11.64 | 534.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 171.31 ms | 82 | 12.10 | 513.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 3 | 30.59 ms | 14 | 67.79 | 91.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 3 | 30.67 ms | 14 | 67.60 | 92.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 30.45 ms | 14 | 68.10 | 91.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 30.22 ms | 14 | 68.62 | 90.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 177.33 ms | 85 | 11.69 | 531.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 177.50 ms | 85 | 11.68 | 532.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 170.81 ms | 82 | 12.14 | 512.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 171.44 ms | 82 | 12.10 | 514.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 176.33 ms | 85 | 11.76 | 528.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 171.65 ms | 82 | 12.08 | 514.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 1920x1080 | 3 | 27.40 ms | 13 | 75.69 | 82.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 1920x1080 | 3 | 26.98 ms | 13 | 76.86 | 80.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 1920x1080 | 3 | 26.95 ms | 12 | 76.94 | 80.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 27.03 ms | 13 | 76.71 | 81.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 175.24 ms | 84 | 11.83 | 525.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 174.22 ms | 84 | 11.90 | 522.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 168.45 ms | 81 | 12.31 | 505.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 167.92 ms | 80 | 12.35 | 503.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 174.38 ms | 84 | 11.89 | 523.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 168.74 ms | 81 | 12.29 | 506.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
