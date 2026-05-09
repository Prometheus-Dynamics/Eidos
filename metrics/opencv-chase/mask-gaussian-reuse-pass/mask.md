# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 25.57 ms | 12 | 81.09 | 511.43 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 25.44 ms | 12 | 81.50 | 508.84 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 25.47 ms | 12 | 81.43 | 509.32 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 25.50 ms | 12 | 81.32 | 509.97 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 25.46 ms | 12 | 81.46 | 509.10 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 25.92 ms | 12 | 80.00 | 518.38 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 25.87 ms | 12 | 80.17 | 517.32 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 25.81 ms | 12 | 80.33 | 516.25 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 27.17 ms | 13 | 76.33 | 543.30 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 27.36 ms | 13 | 75.80 | 547.10 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 27.41 ms | 13 | 75.64 | 548.27 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 27.60 ms | 13 | 75.14 | 551.97 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 27.51 ms | 13 | 75.38 | 550.14 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 27.60 ms | 13 | 75.14 | 551.94 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 27.29 ms | 13 | 75.98 | 545.83 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 27.39 ms | 13 | 75.72 | 547.70 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 27.25 ms | 13 | 76.09 | 545.05 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 27.15 ms | 13 | 76.37 | 543.04 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 27.55 ms | 13 | 75.27 | 550.98 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_adaptive_gaussian | Gaussian-weighted local adaptive threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 27.32 ms | 13 | 75.89 | 546.48 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
