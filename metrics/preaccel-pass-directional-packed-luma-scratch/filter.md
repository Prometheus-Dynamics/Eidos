# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 20 | 13.03 ms | 6 | 159.15 | 260.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 20 | 13.06 ms | 6 | 158.76 | 261.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 12.84 ms | 6 | 161.43 | 256.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 12.32 ms | 5 | 168.25 | 246.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.30 ms | 4 | 201.31 | 206.01 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.50 ms | 5 | 197.42 | 210.07 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 9.74 ms | 4 | 212.84 | 194.85 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 9.68 ms | 4 | 214.25 | 193.57 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.37 ms | 5 | 199.89 | 207.47 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 9.49 ms | 4 | 218.60 | 189.71 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 20 | 13.22 ms | 6 | 156.81 | 264.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 20 | 13.18 ms | 6 | 157.35 | 263.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 13.34 ms | 6 | 155.48 | 266.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 12.91 ms | 6 | 160.64 | 258.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.08 ms | 5 | 187.19 | 221.55 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.73 ms | 5 | 193.16 | 214.70 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 9.89 ms | 4 | 209.69 | 197.78 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 9.86 ms | 4 | 210.36 | 197.14 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.81 ms | 5 | 191.79 | 216.24 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 10.03 ms | 4 | 206.72 | 200.62 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 20 | 14.40 ms | 6 | 144.04 | 287.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 20 | 14.47 ms | 6 | 143.30 | 289.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 14.49 ms | 6 | 143.06 | 289.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 14.10 ms | 6 | 147.01 | 282.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 12.71 ms | 6 | 163.12 | 254.24 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 12.70 ms | 6 | 163.26 | 254.02 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.73 ms | 5 | 176.77 | 234.61 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.83 ms | 5 | 175.34 | 236.52 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 12.88 ms | 6 | 161.03 | 257.55 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 11.87 ms | 5 | 174.67 | 237.43 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
