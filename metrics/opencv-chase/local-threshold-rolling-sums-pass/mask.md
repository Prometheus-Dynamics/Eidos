# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| threshold_sauvola | Sauvola local statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 25.50 ms | 12 | 81.32 | 509.97 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 25.44 ms | 12 | 81.52 | 508.73 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 25.32 ms | 12 | 81.90 | 506.38 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 25.32 ms | 12 | 81.88 | 506.50 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 25.31 ms | 12 | 81.93 | 506.16 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 25.27 ms | 12 | 82.05 | 505.46 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 25.37 ms | 12 | 81.72 | 507.49 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 25.84 ms | 12 | 80.25 | 516.81 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 32.41 ms | 15 | 63.98 | 648.25 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 32.50 ms | 15 | 63.80 | 650.02 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 32.61 ms | 15 | 63.59 | 652.13 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 32.48 ms | 15 | 63.85 | 649.54 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 32.02 ms | 15 | 64.76 | 640.36 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 32.07 ms | 15 | 64.66 | 641.36 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 31.97 ms | 15 | 64.86 | 639.38 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 32.09 ms | 15 | 64.63 | 641.72 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 32.68 ms | 15 | 63.46 | 653.55 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 32.50 ms | 15 | 63.81 | 649.94 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 32.95 ms | 15 | 62.93 | 658.98 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_sauvola | Sauvola local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 32.41 ms | 15 | 63.98 | 648.24 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 24.56 ms | 11 | 84.44 | 491.16 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | R8 | GREY | Native | n/a | 1920x1080 | 20 | 24.48 ms | 11 | 84.71 | 489.58 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | R8 | Native | n/a | 1920x1080 | 20 | 24.59 ms | 11 | 84.31 | 491.89 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 24.51 ms | 11 | 84.62 | 490.10 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 24.47 ms | 11 | 84.73 | 489.48 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | NV12 | GREY | Native | n/a | 1920x1080 | 20 | 24.59 ms | 11 | 84.32 | 491.85 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 24.71 ms | 11 | 83.92 | 494.17 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 24.65 ms | 11 | 84.12 | 493.00 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 32.03 ms | 15 | 64.73 | 640.67 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 32.01 ms | 15 | 64.79 | 640.13 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 33.05 ms | 15 | 62.75 | 660.96 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGB3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 32.07 ms | 15 | 64.66 | 641.36 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 31.78 ms | 15 | 65.25 | 635.60 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGR3 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 31.86 ms | 15 | 65.08 | 637.24 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 31.41 ms | 15 | 66.02 | 628.15 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BG24 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 31.51 ms | 15 | 65.82 | 630.12 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 32.25 ms | 15 | 64.30 | 645.02 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | RGBA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 31.80 ms | 15 | 65.22 | 635.91 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 31.35 ms | 15 | 66.15 | 626.97 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_niblack | Niblack local statistics threshold | BGRA | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 31.33 ms | 15 | 66.19 | 626.55 ms | 2.00 MiB | 1.01 | 0 B | 0 B | 0 | 0 | 0 | no |
