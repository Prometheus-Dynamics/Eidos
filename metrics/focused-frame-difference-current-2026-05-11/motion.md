# Eidos motion Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| camera_frame | difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 120 | 143.94 us | 0 | 14406.20 | 17.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 120 | 145.30 us | 0 | 14271.46 | 17.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 120 | 145.66 us | 0 | 14236.19 | 17.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 120 | 150.03 us | 0 | 13821.05 | 18.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 120 | 146.55 us | 0 | 14149.63 | 17.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 120 | 151.00 us | 0 | 13732.27 | 18.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 1.37 ms | 0 | 1513.15 | 164.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 1.38 ms | 0 | 1498.54 | 166.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.36 ms | 1 | 617.48 | 402.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.40 ms | 1 | 609.70 | 408.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.39 ms | 1 | 612.10 | 406.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.37 ms | 1 | 614.77 | 404.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.51 ms | 1 | 590.12 | 421.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.89 ms | 1 | 532.62 | 467.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.60 ms | 1 | 576.62 | 431.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.55 ms | 1 | 584.21 | 425.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.30 ms | 1 | 628.45 | 395.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.31 ms | 1 | 626.24 | 397.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.41 ms | 1 | 608.39 | 409.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.46 ms | 1 | 599.13 | 415.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | R8 | R8 | Native | Native | 1920x1080 | 120 | 154.54 us | 0 | 13418.06 | 18.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | R8 | GREY | Native | Native | 1920x1080 | 120 | 154.99 us | 0 | 13379.27 | 18.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | GREY | R8 | Native | Native | 1920x1080 | 120 | 156.91 us | 0 | 13215.05 | 18.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | GREY | GREY | Native | Native | 1920x1080 | 120 | 153.37 us | 0 | 13520.16 | 18.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | NV12 | R8 | Native | Native | 1920x1080 | 120 | 153.91 us | 0 | 13472.90 | 18.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | NV12 | GREY | Native | Native | 1920x1080 | 120 | 171.18 us | 0 | 12113.56 | 20.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 1.38 ms | 0 | 1500.59 | 165.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 1.39 ms | 0 | 1494.88 | 166.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.36 ms | 1 | 617.20 | 403.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.61 ms | 1 | 575.17 | 432.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.34 ms | 1 | 621.29 | 400.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.34 ms | 1 | 621.43 | 400.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.53 ms | 1 | 587.69 | 423.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.57 ms | 1 | 580.48 | 428.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.56 ms | 1 | 582.73 | 427.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.53 ms | 1 | 587.63 | 423.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.24 ms | 1 | 640.81 | 388.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.26 ms | 1 | 636.43 | 390.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.51 ms | 1 | 591.04 | 421.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | difference | absolute luma difference with fixed threshold | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 120 | 3.37 ms | 1 | 615.31 | 404.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
