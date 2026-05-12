# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 20 | 93.47 us | 0 | 22184.90 | 1.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 20 | 93.83 us | 0 | 22099.78 | 1.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 83.07 us | 0 | 24963.28 | 1.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 943.84 us | 0 | 2196.98 | 18.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.00 ms | 1 | 692.26 | 59.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.98 ms | 1 | 695.85 | 59.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.95 ms | 1 | 703.43 | 58.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.95 ms | 1 | 703.43 | 58.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.00 ms | 1 | 691.49 | 59.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.93 ms | 1 | 708.51 | 58.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 20 | 321.40 us | 0 | 6451.75 | 6.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 20 | 324.61 us | 0 | 6387.89 | 6.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 323.78 us | 0 | 6404.29 | 6.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 900.87 us | 0 | 2301.77 | 18.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.85 ms | 1 | 728.85 | 56.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.99 ms | 1 | 694.52 | 59.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.91 ms | 1 | 711.73 | 58.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.83 ms | 1 | 733.49 | 56.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.98 ms | 1 | 695.28 | 59.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.86 ms | 1 | 725.43 | 57.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
