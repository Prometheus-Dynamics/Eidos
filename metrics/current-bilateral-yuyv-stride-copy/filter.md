# Eidos filter Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | filter_bilateral | 3x3 bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 30 | 12.46 ms | 6 | 166.40 | 373.84 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | 3x3 bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 30 | 12.16 ms | 5 | 170.47 | 364.92 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | 3x3 bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 12.12 ms | 5 | 171.05 | 363.69 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | 3x3 bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.19 ms | 6 | 157.23 | 395.65 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | 3x3 bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.75 ms | 6 | 150.79 | 412.54 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | 3x3 bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.63 ms | 6 | 152.09 | 409.02 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | 3x3 bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.77 ms | 6 | 150.53 | 413.25 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | 3x3 bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.81 ms | 6 | 150.13 | 414.36 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | 3x3 bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.89 ms | 6 | 149.33 | 416.58 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | 3x3 bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.79 ms | 6 | 150.41 | 413.58 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | 3x3 bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 30 | 12.17 ms | 5 | 170.38 | 365.12 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | 3x3 bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 30 | 12.12 ms | 5 | 171.15 | 363.47 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | 3x3 bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 12.20 ms | 5 | 169.99 | 365.94 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | 3x3 bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.32 ms | 6 | 155.73 | 399.47 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | 3x3 bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.70 ms | 6 | 151.38 | 410.94 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | 3x3 bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.79 ms | 6 | 150.41 | 413.59 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | 3x3 bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.57 ms | 6 | 152.76 | 407.23 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | 3x3 bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.59 ms | 6 | 152.62 | 407.60 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | 3x3 bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.66 ms | 6 | 151.75 | 409.94 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | 3x3 bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.96 ms | 6 | 148.54 | 418.80 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | 3x3 bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 30 | 12.50 ms | 6 | 165.90 | 374.98 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | 3x3 bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 30 | 12.28 ms | 5 | 168.90 | 368.30 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | 3x3 bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 30 | 12.53 ms | 6 | 165.51 | 375.85 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | 3x3 bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.37 ms | 6 | 155.09 | 401.12 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | 3x3 bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.94 ms | 6 | 148.73 | 418.26 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | 3x3 bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.96 ms | 6 | 148.57 | 418.72 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | 3x3 bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 14.16 ms | 6 | 146.41 | 424.89 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | 3x3 bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.95 ms | 6 | 148.63 | 418.55 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | 3x3 bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.65 ms | 6 | 151.87 | 409.61 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | 3x3 bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 30 | 13.85 ms | 6 | 149.70 | 415.55 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
