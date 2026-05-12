# Eidos motion Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| camera_frame | difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 60 | 148.27 us | 0 | 13985.39 | 8.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 60 | 241.42 us | 0 | 8589.29 | 14.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 60 | 246.26 us | 0 | 8420.37 | 14.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 60 | 253.21 us | 0 | 8189.31 | 15.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 60 | 169.72 us | 0 | 12217.84 | 10.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 60 | 166.61 us | 0 | 12445.53 | 10.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.41 ms | 0 | 1465.59 | 84.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.37 ms | 0 | 1509.77 | 82.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.33 ms | 1 | 622.54 | 199.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.30 ms | 1 | 628.46 | 197.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.28 ms | 1 | 633.07 | 196.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.29 ms | 1 | 630.78 | 197.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.42 ms | 1 | 606.38 | 205.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.42 ms | 1 | 605.75 | 205.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.43 ms | 1 | 604.25 | 205.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.39 ms | 1 | 612.42 | 203.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.39 ms | 1 | 611.81 | 203.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.35 ms | 1 | 618.22 | 201.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.36 ms | 1 | 617.86 | 201.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.33 ms | 1 | 622.47 | 199.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 60 | 77.65 us | 0 | 26703.41 | 4.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 60 | 84.55 us | 0 | 24524.55 | 5.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 80.08 us | 0 | 25892.81 | 4.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 864.80 us | 0 | 2397.77 | 51.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.94 ms | 1 | 705.67 | 176.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.95 ms | 1 | 702.95 | 176.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.91 ms | 1 | 712.54 | 174.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.29 ms | 1 | 630.64 | 197.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.00 ms | 1 | 691.31 | 179.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.85 ms | 1 | 727.62 | 170.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 60 | 175.61 us | 0 | 11807.98 | 10.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 60 | 172.85 us | 0 | 11996.67 | 10.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 167.65 us | 0 | 12368.85 | 10.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 950.84 us | 0 | 2180.80 | 57.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.89 ms | 1 | 718.23 | 173.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.88 ms | 1 | 720.78 | 172.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.92 ms | 1 | 710.01 | 175.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.86 ms | 1 | 725.57 | 171.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.81 ms | 1 | 738.40 | 168.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.66 ms | 1 | 778.96 | 159.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 60 | 156.04 us | 0 | 13288.73 | 9.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 60 | 152.62 us | 0 | 13586.77 | 9.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 60 | 154.54 us | 0 | 13417.71 | 9.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 60 | 159.42 us | 0 | 13006.82 | 9.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 60 | 153.04 us | 0 | 13549.31 | 9.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 60 | 245.01 us | 0 | 8463.43 | 14.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.54 ms | 0 | 1344.83 | 92.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 1.41 ms | 0 | 1472.25 | 84.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.26 ms | 1 | 635.36 | 195.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.23 ms | 1 | 641.94 | 193.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.27 ms | 1 | 635.03 | 195.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.27 ms | 1 | 634.45 | 196.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.36 ms | 1 | 617.46 | 201.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.34 ms | 1 | 619.91 | 200.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.29 ms | 1 | 630.26 | 197.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.33 ms | 1 | 622.96 | 199.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.30 ms | 1 | 628.66 | 197.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.30 ms | 1 | 628.11 | 198.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.35 ms | 1 | 618.25 | 201.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 60 | 3.32 ms | 1 | 624.30 | 199.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 60 | 83.92 us | 0 | 24709.25 | 5.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 60 | 83.25 us | 0 | 24909.60 | 4.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 82.41 us | 0 | 25161.08 | 4.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 856.20 us | 0 | 2421.88 | 51.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.90 ms | 1 | 715.99 | 173.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.91 ms | 1 | 713.66 | 174.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.82 ms | 1 | 736.60 | 168.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.86 ms | 1 | 724.02 | 171.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.94 ms | 1 | 704.29 | 176.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.89 ms | 1 | 716.45 | 173.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 60 | 171.94 us | 0 | 12059.95 | 10.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 60 | 170.52 us | 0 | 12160.24 | 10.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 170.58 us | 0 | 12155.89 | 10.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 948.68 us | 0 | 2185.78 | 56.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.87 ms | 1 | 723.71 | 171.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.82 ms | 1 | 734.39 | 169.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.77 ms | 1 | 747.59 | 166.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.83 ms | 1 | 731.67 | 170.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.66 ms | 1 | 566.14 | 219.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.72 ms | 1 | 763.72 | 162.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
