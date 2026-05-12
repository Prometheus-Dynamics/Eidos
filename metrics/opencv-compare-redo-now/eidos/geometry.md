# Eidos geometry Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.42 ms | 0 | 1460.90 | 28.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 20 | 1.43 ms | 0 | 1454.24 | 28.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 1.76 ms | 0 | 1176.71 | 35.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.64 ms | 0 | 1262.40 | 32.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.64 ms | 0 | 1267.27 | 32.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 1.62 ms | 0 | 1278.21 | 32.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 1.76 ms | 0 | 1180.48 | 35.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 1.71 ms | 0 | 1216.10 | 34.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 20 | 61.91 us | 0 | 33492.70 | 1.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 20 | 49.64 us | 0 | 41773.61 | 992.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 135.81 us | 0 | 15268.28 | 2.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 127.22 us | 0 | 16298.81 | 2.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 118.20 us | 0 | 17543.74 | 2.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 158.08 us | 0 | 13117.33 | 3.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 183.02 us | 0 | 11329.85 | 3.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 200.19 us | 0 | 10358.31 | 4.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
