# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 40 | 325.77 us | 0 | 6365.27 | 13.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 40 | 328.18 us | 0 | 6318.58 | 13.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 40 | 316.86 us | 0 | 6544.19 | 12.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 893.39 us | 0 | 2321.05 | 35.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 2.86 ms | 1 | 724.40 | 114.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 2.84 ms | 1 | 730.77 | 113.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 2.80 ms | 1 | 739.82 | 112.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 2.81 ms | 1 | 738.24 | 112.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 2.84 ms | 1 | 729.28 | 113.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 2.78 ms | 1 | 746.33 | 111.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
