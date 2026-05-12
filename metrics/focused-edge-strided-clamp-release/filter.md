# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.46 | 45.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.83 | 45.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 466.02 | 44.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.61 ms | 2 | 449.98 | 46.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.84 ms | 13 | 71.89 | 288.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 29.19 ms | 14 | 71.04 | 291.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.60 ms | 13 | 72.49 | 286.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.32 ms | 13 | 73.23 | 283.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 29.61 ms | 14 | 70.02 | 296.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 28.96 ms | 13 | 71.60 | 289.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.64 ms | 3 | 271.28 | 76.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 7.72 ms | 3 | 268.45 | 77.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 7.74 ms | 3 | 267.81 | 77.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 7.78 ms | 3 | 266.38 | 77.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.74 ms | 5 | 192.98 | 107.45 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.46 ms | 5 | 198.24 | 104.60 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.71 ms | 4 | 213.45 | 97.15 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.76 ms | 4 | 212.38 | 97.63 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.51 ms | 5 | 197.34 | 105.08 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.64 ms | 4 | 215.12 | 96.39 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 8.15 ms | 3 | 254.52 | 81.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.02 ms | 3 | 258.69 | 80.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.36 ms | 4 | 247.97 | 83.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 8.19 ms | 3 | 253.26 | 81.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.92 ms | 5 | 189.81 | 109.24 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.96 ms | 5 | 189.28 | 109.55 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.60 ms | 5 | 195.58 | 106.02 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.28 ms | 4 | 201.74 | 102.79 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.43 ms | 5 | 181.44 | 114.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prewitt_edges | 3x3 Prewitt edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.27 ms | 4 | 201.86 | 102.73 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.60 ms | 4 | 216.00 | 96.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 10 | 8.94 ms | 4 | 231.87 | 89.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 8.91 ms | 4 | 232.70 | 89.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.35 ms | 4 | 221.75 | 93.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.84 ms | 6 | 149.82 | 138.41 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.75 ms | 6 | 162.69 | 127.46 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.17 ms | 5 | 170.44 | 121.66 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.04 ms | 5 | 172.23 | 120.40 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.08 ms | 6 | 158.52 | 130.81 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scharr_edges | 3x3 Scharr edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.46 ms | 6 | 166.48 | 124.55 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
