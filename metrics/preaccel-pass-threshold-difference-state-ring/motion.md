# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold_difference | low/high threshold luma hysteresis motion mask | R8 | R8 | Native | n/a | 1920x1080 | 50 | 1.05 ms | 0 | 1979.23 | 52.38 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | GREY | R8 | Native | n/a | 1920x1080 | 50 | 1.06 ms | 0 | 1963.22 | 52.81 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | NV12 | R8 | Native | n/a | 1920x1080 | 50 | 1.05 ms | 0 | 1979.42 | 52.38 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 50 | 2.47 ms | 1 | 838.77 | 123.61 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 50 | 5.25 ms | 2 | 395.14 | 262.39 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 50 | 5.22 ms | 2 | 397.14 | 261.07 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 50 | 5.14 ms | 2 | 403.43 | 257.00 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 50 | 5.18 ms | 2 | 400.29 | 259.01 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 50 | 5.15 ms | 2 | 402.56 | 257.55 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_difference | low/high threshold luma hysteresis motion mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 50 | 5.16 ms | 2 | 401.75 | 258.07 ms | 5.66 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
