# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 20 | 86.23 us | 0 | 24047.32 | 1.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 20 | 84.61 us | 0 | 24506.87 | 1.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 87.14 us | 0 | 23795.10 | 1.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 873.58 us | 0 | 2373.67 | 17.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 4.08 ms | 1 | 508.23 | 81.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 4.08 ms | 1 | 508.35 | 81.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 4.09 ms | 1 | 507.02 | 81.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 4.02 ms | 1 | 515.90 | 80.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 4.15 ms | 2 | 499.97 | 82.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 4.06 ms | 1 | 510.94 | 81.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.65 ms | 1 | 781.56 | 53.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | GREY | R8 | Native | n/a | 1920x1080 | 20 | 2.61 ms | 1 | 795.03 | 52.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 2.59 ms | 1 | 801.88 | 51.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.70 ms | 1 | 767.27 | 54.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.82 ms | 2 | 355.99 | 116.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.89 ms | 2 | 352.23 | 117.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.87 ms | 2 | 353.40 | 117.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.95 ms | 2 | 348.69 | 118.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.93 ms | 2 | 349.84 | 118.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 6.06 ms | 2 | 342.43 | 121.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
