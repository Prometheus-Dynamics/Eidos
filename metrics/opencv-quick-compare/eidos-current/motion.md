# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 20 | 161.54 us | 0 | 12836.61 | 3.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 20 | 159.50 us | 0 | 13000.95 | 3.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 20 | 159.49 us | 0 | 13001.85 | 3.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 20 | 162.59 us | 0 | 12753.94 | 3.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 20 | 163.59 us | 0 | 12675.98 | 3.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 20 | 161.84 us | 0 | 12812.89 | 3.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.47 ms | 0 | 1406.39 | 29.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.47 ms | 0 | 1413.13 | 29.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.44 ms | 2 | 467.31 | 88.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.58 ms | 2 | 452.72 | 91.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.57 ms | 2 | 454.10 | 91.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.51 ms | 2 | 459.72 | 90.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.54 ms | 2 | 456.62 | 90.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.50 ms | 2 | 460.43 | 90.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.36 ms | 2 | 475.19 | 87.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.34 ms | 2 | 477.78 | 86.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.35 ms | 2 | 476.52 | 87.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.48 ms | 2 | 462.56 | 89.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.88 ms | 2 | 425.11 | 97.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.44 ms | 2 | 467.01 | 88.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 20 | 336.56 us | 0 | 6161.11 | 6.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 20 | 324.97 us | 0 | 6380.84 | 6.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 322.43 us | 0 | 6431.08 | 6.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 927.41 us | 0 | 2235.90 | 18.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.64 ms | 1 | 569.45 | 72.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.73 ms | 1 | 556.59 | 74.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.71 ms | 1 | 558.18 | 74.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.76 ms | 1 | 551.45 | 75.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.74 ms | 1 | 554.70 | 74.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.80 ms | 1 | 545.67 | 76.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
