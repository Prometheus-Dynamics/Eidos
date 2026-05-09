# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 14.49 ms | 6 | 143.10 | 289.81 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 14.20 ms | 6 | 146.07 | 283.93 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 14.56 ms | 7 | 142.39 | 291.26 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 14.95 ms | 7 | 138.68 | 299.05 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 14.37 ms | 6 | 144.31 | 287.38 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 14.70 ms | 7 | 141.04 | 294.04 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 15.60 ms | 7 | 132.94 | 311.96 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 16.17 ms | 7 | 128.24 | 323.39 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 15.48 ms | 7 | 133.95 | 309.61 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 16.12 ms | 7 | 128.62 | 322.44 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 15.95 ms | 7 | 130.01 | 319.00 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 16.06 ms | 7 | 129.14 | 321.15 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 15.44 ms | 7 | 134.32 | 308.77 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 15.36 ms | 7 | 134.97 | 307.26 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 15.34 ms | 7 | 135.17 | 306.81 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 15.88 ms | 7 | 130.54 | 317.70 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 15.79 ms | 7 | 131.33 | 315.78 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 16.46 ms | 7 | 125.98 | 329.19 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 15.96 ms | 7 | 129.96 | 319.10 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_hysteresis | two-level 8-connected hysteresis threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 15.79 ms | 7 | 131.29 | 315.89 ms | 9.98 MiB | 5.05 | 0 B | 0 B | 0 | 0 | 0 | no |
