# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 20 | 12.08 ms | 5 | 171.61 | 241.67 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 20 | 11.91 ms | 5 | 174.12 | 238.19 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 11.90 ms | 5 | 174.29 | 237.95 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.96 ms | 5 | 173.40 | 239.17 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 25.00 ms | 12 | 82.94 | 500.00 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 24.97 ms | 12 | 83.05 | 499.37 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 24.89 ms | 12 | 83.32 | 497.74 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 25.05 ms | 12 | 82.77 | 501.03 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 25.06 ms | 12 | 82.76 | 501.10 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 24.91 ms | 12 | 83.23 | 498.27 ms | 9 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 20 | 11.96 ms | 5 | 173.43 | 239.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 20 | 11.90 ms | 5 | 174.28 | 237.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 11.89 ms | 5 | 174.45 | 237.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.93 ms | 5 | 173.86 | 238.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 24.94 ms | 12 | 83.16 | 498.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 25.04 ms | 12 | 82.81 | 500.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 24.85 ms | 11 | 83.44 | 497.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 25.60 ms | 12 | 81.02 | 511.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 25.18 ms | 12 | 82.34 | 503.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 24.82 ms | 11 | 83.53 | 496.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
