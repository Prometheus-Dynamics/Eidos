# Eidos filter Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 40 | 6.91 ms | 3 | 300.08 | 276.40 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 40 | 6.67 ms | 3 | 310.88 | 266.80 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 40 | 6.62 ms | 3 | 313.20 | 264.82 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 6.33 ms | 3 | 327.53 | 253.24 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.76 ms | 3 | 267.16 | 310.46 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.92 ms | 3 | 261.77 | 316.85 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.83 ms | 3 | 264.94 | 313.07 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.67 ms | 3 | 270.48 | 306.66 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.66 ms | 3 | 270.75 | 306.35 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.86 ms | 3 | 263.69 | 314.55 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 40 | 6.83 ms | 3 | 303.79 | 273.03 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 40 | 6.74 ms | 3 | 307.58 | 269.67 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 40 | 6.81 ms | 3 | 304.32 | 272.55 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 6.53 ms | 3 | 317.75 | 261.03 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.79 ms | 3 | 266.34 | 311.42 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.65 ms | 3 | 270.94 | 306.13 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.69 ms | 3 | 269.49 | 307.78 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.66 ms | 3 | 270.79 | 306.31 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.79 ms | 3 | 266.24 | 311.53 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.75 ms | 3 | 267.54 | 310.02 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 40 | 6.68 ms | 3 | 310.23 | 267.36 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | GREY | R8 | Native | n/a | 1920x1080 | 40 | 6.60 ms | 3 | 314.40 | 263.82 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | NV12 | R8 | Native | n/a | 1920x1080 | 40 | 6.71 ms | 3 | 308.88 | 268.53 ms | 4.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 6.54 ms | 3 | 317.25 | 261.44 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.73 ms | 3 | 268.24 | 309.22 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.72 ms | 3 | 268.46 | 308.96 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.63 ms | 3 | 271.63 | 305.35 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.76 ms | 3 | 267.22 | 310.39 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.64 ms | 3 | 271.27 | 305.76 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | filter_bilateral | radius-1 disc bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 40 | 7.72 ms | 3 | 268.77 | 308.61 ms | 9.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
