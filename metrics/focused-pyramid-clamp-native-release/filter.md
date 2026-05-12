# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1827.01 | 11.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 10 | 970.34 us | 0 | 2136.99 | 9.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2047.68 | 10.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 948.14 us | 0 | 2187.02 | 9.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.30 ms | 3 | 284.20 | 72.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.44 ms | 3 | 278.77 | 74.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.88 ms | 3 | 301.51 | 68.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.79 ms | 3 | 305.59 | 67.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.20 ms | 3 | 288.20 | 71.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 6.86 ms | 3 | 302.32 | 68.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
