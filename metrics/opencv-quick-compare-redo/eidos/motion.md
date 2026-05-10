# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 20 | 159.87 us | 0 | 12970.70 | 3.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 20 | 160.09 us | 0 | 12952.39 | 3.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 20 | 161.16 us | 0 | 12866.88 | 3.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 20 | 161.98 us | 0 | 12801.50 | 3.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 20 | 171.63 us | 0 | 12081.73 | 3.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 20 | 166.04 us | 0 | 12488.78 | 3.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.49 ms | 0 | 1389.94 | 29.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 1.46 ms | 0 | 1420.97 | 29.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.24 ms | 2 | 489.36 | 84.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.19 ms | 2 | 494.98 | 83.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.21 ms | 2 | 492.43 | 84.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.13 ms | 1 | 501.99 | 82.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.14 ms | 1 | 500.90 | 82.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.36 ms | 2 | 476.05 | 87.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.15 ms | 2 | 499.75 | 82.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.12 ms | 1 | 503.23 | 82.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.12 ms | 1 | 503.49 | 82.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.17 ms | 2 | 496.79 | 83.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.11 ms | 1 | 504.33 | 82.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 20 | 4.14 ms | 1 | 501.08 | 82.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 20 | 85.66 us | 0 | 24208.46 | 1.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 20 | 80.29 us | 0 | 25826.38 | 1.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 79.55 us | 0 | 26068.26 | 1.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 899.12 us | 0 | 2306.25 | 17.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.90 ms | 1 | 713.96 | 58.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.91 ms | 1 | 712.50 | 58.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.82 ms | 1 | 736.56 | 56.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.82 ms | 1 | 735.01 | 56.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.91 ms | 1 | 713.29 | 58.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.81 ms | 1 | 737.49 | 56.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 20 | 314.11 us | 0 | 6601.55 | 6.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 20 | 317.20 us | 0 | 6537.28 | 6.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 316.46 us | 0 | 6552.49 | 6.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 937.17 us | 0 | 2212.62 | 18.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.82 ms | 1 | 736.47 | 56.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.95 ms | 1 | 702.41 | 59.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.84 ms | 1 | 729.73 | 56.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.79 ms | 1 | 742.31 | 55.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.83 ms | 1 | 732.26 | 56.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.82 ms | 1 | 736.21 | 56.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
