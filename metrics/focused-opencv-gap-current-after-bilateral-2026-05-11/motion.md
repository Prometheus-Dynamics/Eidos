# Eidos motion Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 60 | 73.41 us | 0 | 28248.37 | 4.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 60 | 73.44 us | 0 | 28235.29 | 4.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 77.15 us | 0 | 26878.90 | 4.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 878.75 us | 0 | 2359.70 | 52.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.83 ms | 1 | 732.83 | 169.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.86 ms | 1 | 724.99 | 171.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.75 ms | 1 | 753.26 | 165.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.75 ms | 1 | 753.63 | 165.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.85 ms | 1 | 726.63 | 171.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.74 ms | 1 | 756.23 | 164.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 60 | 156.92 us | 0 | 13214.04 | 9.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 60 | 157.19 us | 0 | 13191.85 | 9.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 157.50 us | 0 | 13165.88 | 9.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 906.45 us | 0 | 2287.60 | 54.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.96 ms | 1 | 523.42 | 237.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.01 ms | 1 | 517.14 | 240.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.11 ms | 1 | 667.20 | 186.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.16 ms | 1 | 655.98 | 189.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.04 ms | 1 | 513.79 | 242.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.73 ms | 1 | 759.15 | 163.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 60 | 76.69 us | 0 | 27040.14 | 4.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 60 | 74.83 us | 0 | 27711.55 | 4.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 74.92 us | 0 | 27676.41 | 4.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 840.38 us | 0 | 2467.45 | 50.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.82 ms | 1 | 735.15 | 169.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.83 ms | 1 | 731.84 | 170.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.75 ms | 1 | 755.15 | 164.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.74 ms | 1 | 757.30 | 164.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.82 ms | 1 | 736.13 | 169.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.79 ms | 1 | 742.73 | 167.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 60 | 161.12 us | 0 | 12869.59 | 9.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 60 | 165.59 us | 0 | 12522.57 | 9.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 156.46 us | 0 | 13253.57 | 9.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 897.87 us | 0 | 2309.48 | 53.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.97 ms | 1 | 522.06 | 238.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.95 ms | 1 | 524.37 | 237.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.14 ms | 1 | 660.51 | 188.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.11 ms | 1 | 666.57 | 186.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.05 ms | 1 | 512.35 | 242.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.75 ms | 1 | 753.26 | 165.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 60 | 75.83 us | 0 | 27343.57 | 4.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 60 | 74.49 us | 0 | 27836.55 | 4.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 71.81 us | 0 | 28874.99 | 4.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 844.43 us | 0 | 2455.63 | 50.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.87 ms | 1 | 723.73 | 171.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.88 ms | 1 | 719.77 | 172.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.79 ms | 1 | 744.54 | 167.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.77 ms | 1 | 748.36 | 166.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.91 ms | 1 | 713.45 | 174.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.78 ms | 1 | 745.60 | 166.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | R8 | R8 | Native | n/a | 1920x1080 | 60 | 157.97 us | 0 | 13126.79 | 9.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | GREY | R8 | Native | n/a | 1920x1080 | 60 | 158.84 us | 0 | 13054.40 | 9.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 159.99 us | 0 | 12961.22 | 9.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 923.56 us | 0 | 2245.23 | 55.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.08 ms | 1 | 508.26 | 244.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.01 ms | 1 | 517.43 | 240.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.18 ms | 1 | 652.21 | 190.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.14 ms | 1 | 659.42 | 188.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 4.01 ms | 1 | 516.57 | 240.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | scene_change | global absolute luma scene-change sum | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 2.85 ms | 1 | 727.94 | 170.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
