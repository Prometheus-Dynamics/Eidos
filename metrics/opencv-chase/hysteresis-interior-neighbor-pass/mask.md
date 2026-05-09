# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 9.40 ms | 4 | 220.64 | 187.96 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 9.43 ms | 4 | 219.85 | 188.64 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 9.36 ms | 4 | 221.46 | 187.26 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 9.36 ms | 4 | 221.48 | 187.25 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 9.45 ms | 4 | 219.52 | 188.92 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 9.37 ms | 4 | 221.28 | 187.42 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 9.89 ms | 4 | 209.76 | 197.71 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 9.94 ms | 4 | 208.56 | 198.85 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.78 ms | 5 | 176.04 | 235.58 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 11.39 ms | 5 | 182.11 | 227.73 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.38 ms | 5 | 182.26 | 227.55 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 11.44 ms | 5 | 181.25 | 228.81 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.38 ms | 5 | 182.23 | 227.58 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 11.39 ms | 5 | 182.03 | 227.83 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.45 ms | 5 | 181.06 | 229.05 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 11.58 ms | 5 | 179.09 | 231.57 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.59 ms | 5 | 178.90 | 231.82 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 11.58 ms | 5 | 179.03 | 231.64 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.57 ms | 5 | 179.15 | 231.49 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 11.67 ms | 5 | 177.71 | 233.37 ms | 3.98 MiB | 2.01 | 0 B | 0 B | 0 | 0 | 0 | no |
