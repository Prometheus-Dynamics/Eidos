# Eidos motion Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 80 | 82.39 us | 0 | 25167.19 | 6.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 80 | 76.55 us | 0 | 27089.59 | 6.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 80 | 73.51 us | 0 | 28207.26 | 5.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 862.43 us | 0 | 2404.36 | 68.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.72 ms | 1 | 557.44 | 297.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.72 ms | 1 | 557.14 | 297.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 2.96 ms | 1 | 701.33 | 236.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 2.94 ms | 1 | 705.22 | 235.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.65 ms | 1 | 567.73 | 292.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.12 ms | 1 | 664.80 | 249.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 80 | 76.38 us | 0 | 27149.18 | 6.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 80 | 76.53 us | 0 | 27094.90 | 6.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 80 | 77.96 us | 0 | 26597.91 | 6.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 841.93 us | 0 | 2462.90 | 67.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.75 ms | 1 | 553.06 | 299.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.70 ms | 1 | 561.15 | 295.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 2.94 ms | 1 | 705.60 | 235.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 2.96 ms | 1 | 700.06 | 236.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.72 ms | 1 | 557.13 | 297.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.12 ms | 1 | 664.32 | 249.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | R8 | R8 | Native | n/a | 1920x1080 | 80 | 77.19 us | 0 | 26863.93 | 6.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | GREY | R8 | Native | n/a | 1920x1080 | 80 | 85.62 us | 0 | 24217.79 | 6.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | NV12 | R8 | Native | n/a | 1920x1080 | 80 | 81.32 us | 0 | 25500.52 | 6.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 852.04 us | 0 | 2433.69 | 68.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.66 ms | 1 | 566.46 | 292.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.65 ms | 1 | 568.79 | 291.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.02 ms | 1 | 687.58 | 241.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 2.99 ms | 1 | 694.47 | 238.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.69 ms | 1 | 561.48 | 295.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | absolute_difference | absolute luma difference heat map | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 3.15 ms | 1 | 657.82 | 252.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
