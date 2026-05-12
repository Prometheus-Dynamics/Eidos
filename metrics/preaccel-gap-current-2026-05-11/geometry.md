# Eidos geometry Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 30 | 1.42 ms | 0 | 1464.14 | 42.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 30 | 1.41 ms | 0 | 1467.21 | 42.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 30 | 1.56 ms | 0 | 1325.83 | 46.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 30 | 1.63 ms | 0 | 1269.38 | 49.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 30 | 1.59 ms | 0 | 1306.37 | 47.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 30 | 1.64 ms | 0 | 1265.48 | 49.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 30 | 1.89 ms | 0 | 1097.81 | 56.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 30 | 1.85 ms | 0 | 1122.01 | 55.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 30 | 57.77 us | 0 | 35893.44 | 1.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 30 | 44.28 us | 0 | 46826.10 | 1.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 30 | 134.51 us | 0 | 15415.50 | 4.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 30 | 125.77 us | 0 | 16487.76 | 3.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 30 | 119.75 us | 0 | 17316.51 | 3.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 30 | 121.03 us | 0 | 17132.38 | 3.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 30 | 187.58 us | 0 | 11054.54 | 5.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 30 | 199.22 us | 0 | 10408.54 | 5.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 30 | 1.50 ms | 0 | 1383.55 | 44.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 30 | 1.41 ms | 0 | 1473.32 | 42.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 30 | 1.65 ms | 0 | 1258.72 | 49.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 30 | 1.66 ms | 0 | 1249.77 | 49.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 30 | 1.64 ms | 0 | 1260.85 | 49.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 30 | 1.72 ms | 0 | 1203.61 | 51.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 30 | 1.87 ms | 0 | 1107.99 | 56.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 30 | 1.99 ms | 0 | 1042.83 | 59.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 30 | 55.33 us | 0 | 37478.99 | 1.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 30 | 45.58 us | 0 | 45498.63 | 1.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 30 | 132.12 us | 0 | 15695.18 | 3.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 30 | 126.78 us | 0 | 16356.15 | 3.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 30 | 143.01 us | 0 | 14499.38 | 4.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 30 | 127.23 us | 0 | 16298.04 | 3.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 30 | 191.34 us | 0 | 10837.48 | 5.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 30 | 207.75 us | 0 | 9981.47 | 6.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 30 | 1.45 ms | 0 | 1429.55 | 43.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 30 | 1.52 ms | 0 | 1365.91 | 45.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 30 | 1.78 ms | 0 | 1167.28 | 53.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 30 | 1.72 ms | 0 | 1206.82 | 51.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 30 | 1.66 ms | 0 | 1251.69 | 49.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 30 | 1.71 ms | 0 | 1210.94 | 51.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 30 | 1.90 ms | 0 | 1093.50 | 56.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 30 | 1.92 ms | 0 | 1081.43 | 57.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 30 | 74.05 us | 0 | 28001.57 | 2.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 30 | 49.55 us | 0 | 41844.42 | 1.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 30 | 162.62 us | 0 | 12750.89 | 4.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 30 | 137.27 us | 0 | 15106.22 | 4.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 30 | 129.82 us | 0 | 15972.89 | 3.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 30 | 136.79 us | 0 | 15158.78 | 4.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 30 | 226.78 us | 0 | 9143.62 | 6.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 30 | 198.60 us | 0 | 10441.09 | 5.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
