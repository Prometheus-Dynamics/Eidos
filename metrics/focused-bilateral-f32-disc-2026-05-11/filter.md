# Eidos filter Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 80 | 14.12 ms | 6 | 146.85 | 1129.62 ms | 1.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 80 | 13.88 ms | 6 | 149.42 | 1110.21 ms | 1.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 80 | 13.84 ms | 6 | 149.85 | 1107.06 ms | 1.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 12.82 ms | 6 | 161.69 | 1025.95 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.74 ms | 7 | 140.72 | 1178.85 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.79 ms | 7 | 140.18 | 1183.43 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.98 ms | 7 | 138.47 | 1198.04 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 15.30 ms | 7 | 135.51 | 1224.14 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 15.08 ms | 7 | 137.53 | 1206.21 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.81 ms | 7 | 139.99 | 1185.01 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 80 | 15.36 ms | 7 | 135.02 | 1228.64 ms | 1.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 80 | 15.46 ms | 7 | 134.11 | 1236.99 ms | 1.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 80 | 15.37 ms | 7 | 134.90 | 1229.73 ms | 1.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.73 ms | 7 | 140.77 | 1178.43 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.33 ms | 6 | 144.75 | 1146.05 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.14 ms | 6 | 146.66 | 1131.10 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.12 ms | 6 | 146.83 | 1129.80 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.17 ms | 6 | 146.32 | 1133.71 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.51 ms | 6 | 142.90 | 1160.90 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.25 ms | 6 | 145.48 | 1140.31 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 80 | 13.81 ms | 6 | 150.19 | 1104.50 ms | 1.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 80 | 13.89 ms | 6 | 149.34 | 1110.81 ms | 1.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 80 | 13.88 ms | 6 | 149.43 | 1110.13 ms | 1.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 12.93 ms | 6 | 160.41 | 1034.12 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.16 ms | 6 | 146.48 | 1132.50 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.07 ms | 6 | 147.41 | 1125.34 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.61 ms | 7 | 141.92 | 1168.88 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.41 ms | 6 | 143.87 | 1153.08 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.12 ms | 6 | 146.83 | 1129.77 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 80 | 14.15 ms | 6 | 146.56 | 1131.87 ms | 6.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
