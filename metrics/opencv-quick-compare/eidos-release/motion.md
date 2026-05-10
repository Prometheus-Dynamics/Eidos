# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 20 | 96.67 us | 0 | 21450.29 | 1.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 20 | 90.12 us | 0 | 23008.04 | 1.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 90.28 us | 0 | 22969.56 | 1.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 897.33 us | 0 | 2310.86 | 17.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.91 ms | 1 | 530.23 | 78.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.94 ms | 1 | 525.77 | 78.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.92 ms | 1 | 528.72 | 78.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.92 ms | 1 | 529.57 | 78.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.93 ms | 1 | 527.39 | 78.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 3.90 ms | 1 | 531.81 | 77.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.78 ms | 1 | 745.37 | 55.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | GREY | R8 | Native | n/a | 1920x1080 | 20 | 2.77 ms | 1 | 749.77 | 55.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 2.76 ms | 1 | 751.28 | 55.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.64 ms | 1 | 785.32 | 52.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.94 ms | 2 | 348.94 | 118.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.95 ms | 2 | 348.63 | 118.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.85 ms | 2 | 354.16 | 117.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.94 ms | 2 | 349.29 | 118.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 6.00 ms | 2 | 345.38 | 120.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.92 ms | 2 | 350.16 | 118.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
