# Eidos geometry Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| random | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1453.51 | 14.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.53 ms | 0 | 1356.40 | 15.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.30 ms | 1 | 901.68 | 23.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1197.42 | 17.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1190.81 | 17.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.83 ms | 0 | 1130.27 | 18.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.20 ms | 1 | 942.72 | 22.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.12 ms | 1 | 976.74 | 21.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 86.13 us | 0 | 24075.24 | 861.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 61.76 us | 0 | 33573.50 | 617.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 201.86 us | 0 | 10272.47 | 2.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 178.74 us | 0 | 11601.47 | 1.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 199.23 us | 0 | 10408.18 | 1.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 193.91 us | 0 | 10693.46 | 1.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 307.81 us | 0 | 6736.56 | 3.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 431.51 us | 0 | 4805.42 | 4.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.49 ms | 0 | 1389.17 | 14.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.51 ms | 0 | 1372.94 | 15.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.81 ms | 0 | 1148.38 | 18.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.79 ms | 0 | 1159.34 | 17.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1185.09 | 17.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.79 ms | 0 | 1161.34 | 17.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1093.67 | 18.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.84 ms | 0 | 1129.96 | 18.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 95.74 us | 0 | 21659.56 | 957.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.98 us | 0 | 39136.34 | 529.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 231.76 us | 0 | 8947.26 | 2.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 235.10 us | 0 | 8820.15 | 2.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 208.75 us | 0 | 9933.32 | 2.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 244.75 us | 0 | 8472.42 | 2.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 291.36 us | 0 | 7116.87 | 2.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 331.10 us | 0 | 6262.78 | 3.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
