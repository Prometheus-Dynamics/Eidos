# Eidos geometry Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| camera_frame | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 50 | 1.49 ms | 0 | 1392.42 | 74.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 50 | 1.45 ms | 0 | 1430.01 | 72.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 50 | 1.70 ms | 0 | 1220.82 | 84.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 50 | 1.80 ms | 0 | 1149.50 | 90.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 50 | 1.72 ms | 0 | 1205.15 | 86.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 50 | 1.65 ms | 0 | 1260.53 | 82.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 50 | 1.83 ms | 0 | 1133.69 | 91.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 50 | 1.85 ms | 0 | 1118.17 | 92.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 50 | 50.71 us | 0 | 40891.34 | 2.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 50 | 47.50 us | 0 | 43658.41 | 2.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 50 | 128.92 us | 0 | 16083.89 | 6.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 50 | 147.91 us | 0 | 14018.86 | 7.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 50 | 126.26 us | 0 | 16423.51 | 6.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 50 | 124.84 us | 0 | 16609.53 | 6.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 50 | 167.84 us | 0 | 12354.99 | 8.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 50 | 188.05 us | 0 | 11026.97 | 9.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 50 | 1.45 ms | 0 | 1430.63 | 72.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 50 | 1.51 ms | 0 | 1375.00 | 75.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 50 | 1.66 ms | 0 | 1252.89 | 82.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 50 | 1.69 ms | 0 | 1228.10 | 84.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 50 | 1.75 ms | 0 | 1183.10 | 87.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 50 | 1.60 ms | 0 | 1292.88 | 80.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 50 | 1.85 ms | 0 | 1121.96 | 92.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 50 | 1.79 ms | 0 | 1160.58 | 89.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 50 | 57.13 us | 0 | 36295.53 | 2.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 50 | 45.55 us | 0 | 45522.60 | 2.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 50 | 118.62 us | 0 | 17481.47 | 5.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 50 | 142.27 us | 0 | 14574.80 | 7.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 50 | 116.76 us | 0 | 17759.51 | 5.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 50 | 133.23 us | 0 | 15563.95 | 6.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 50 | 180.79 us | 0 | 11469.47 | 9.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 50 | 185.49 us | 0 | 11178.98 | 9.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
