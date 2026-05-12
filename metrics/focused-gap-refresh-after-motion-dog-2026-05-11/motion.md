# Eidos motion Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| camera_frame | difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 60 | 148.10 us | 0 | 14001.63 | 8.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 60 | 147.70 us | 0 | 14039.36 | 8.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 60 | 150.17 us | 0 | 13808.35 | 9.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 60 | 147.45 us | 0 | 14063.26 | 8.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 60 | 157.04 us | 0 | 13204.28 | 9.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 60 | 151.08 us | 0 | 13725.36 | 9.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.35 ms | 0 | 1538.15 | 80.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.35 ms | 0 | 1535.94 | 81.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.33 ms | 1 | 623.35 | 199.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.31 ms | 1 | 627.33 | 198.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.29 ms | 1 | 629.61 | 197.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.35 ms | 1 | 619.03 | 200.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.34 ms | 1 | 621.08 | 200.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.33 ms | 1 | 621.84 | 200.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.33 ms | 1 | 622.41 | 199.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.33 ms | 1 | 622.67 | 199.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.32 ms | 1 | 624.87 | 199.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.55 ms | 1 | 584.14 | 212.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.36 ms | 1 | 617.53 | 201.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.34 ms | 1 | 621.07 | 200.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 60 | 82.93 us | 0 | 25003.32 | 4.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 60 | 78.58 us | 0 | 26388.73 | 4.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 80.89 us | 0 | 25635.76 | 4.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 883.89 us | 0 | 2345.99 | 53.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.92 ms | 1 | 709.49 | 175.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.93 ms | 1 | 706.66 | 176.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.85 ms | 1 | 728.79 | 170.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.89 ms | 1 | 718.46 | 173.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.92 ms | 1 | 709.55 | 175.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.86 ms | 1 | 724.38 | 171.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 60 | 167.95 us | 0 | 12346.75 | 10.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 60 | 164.73 us | 0 | 12587.72 | 9.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 162.97 us | 0 | 12723.74 | 9.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 919.45 us | 0 | 2255.26 | 55.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.86 ms | 1 | 726.09 | 171.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.88 ms | 1 | 720.78 | 172.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.88 ms | 1 | 720.58 | 172.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.86 ms | 1 | 725.66 | 171.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.84 ms | 1 | 728.96 | 170.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.67 ms | 1 | 777.75 | 159.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 60 | 151.79 us | 0 | 13660.62 | 9.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 60 | 151.71 us | 0 | 13667.91 | 9.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 60 | 152.78 us | 0 | 13572.46 | 9.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 60 | 148.51 us | 0 | 13962.79 | 8.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 60 | 147.30 us | 0 | 14077.58 | 8.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 60 | 148.20 us | 0 | 13991.71 | 8.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.37 ms | 0 | 1518.51 | 81.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.37 ms | 0 | 1518.54 | 81.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.24 ms | 1 | 640.33 | 194.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.24 ms | 1 | 639.68 | 194.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.28 ms | 1 | 632.07 | 196.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.32 ms | 1 | 624.73 | 199.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.39 ms | 1 | 612.11 | 203.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.34 ms | 1 | 621.48 | 200.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.35 ms | 1 | 618.77 | 201.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.42 ms | 1 | 606.90 | 205.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.40 ms | 1 | 609.16 | 204.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.27 ms | 1 | 634.08 | 196.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.25 ms | 1 | 637.87 | 195.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.88 ms | 1 | 533.84 | 233.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 60 | 86.63 us | 0 | 23937.39 | 5.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 60 | 84.48 us | 0 | 24545.45 | 5.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 78.53 us | 0 | 26403.85 | 4.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 860.97 us | 0 | 2408.45 | 51.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.85 ms | 1 | 726.34 | 171.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.49 ms | 1 | 594.88 | 209.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.82 ms | 1 | 736.18 | 169.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.78 ms | 1 | 747.22 | 166.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.89 ms | 1 | 716.40 | 173.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.78 ms | 1 | 745.17 | 166.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 60 | 169.12 us | 0 | 12261.33 | 10.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 60 | 170.22 us | 0 | 12181.67 | 10.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 162.26 us | 0 | 12779.65 | 9.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 950.08 us | 0 | 2182.56 | 57.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.77 ms | 1 | 749.16 | 166.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.78 ms | 1 | 745.28 | 166.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.77 ms | 1 | 749.06 | 166.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.78 ms | 1 | 747.09 | 166.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.72 ms | 1 | 762.12 | 163.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.64 ms | 1 | 785.03 | 158.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
