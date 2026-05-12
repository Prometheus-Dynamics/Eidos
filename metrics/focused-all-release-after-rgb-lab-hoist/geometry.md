# Eidos geometry Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.27 | 62.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.13 | 62.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.39 | 62.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.33 ms | 3 | 327.57 | 63.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.53 | 63.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.32 ms | 3 | 328.00 | 63.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 7.21 ms | 3 | 287.74 | 72.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 7.71 ms | 3 | 269.10 | 77.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 154.29 us | 0 | 13439.19 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 175.06 us | 0 | 11844.88 | 1.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.02 ms | 2 | 344.22 | 60.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.75 | 53.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.36 | 53.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.25 ms | 2 | 394.77 | 52.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.08 ms | 2 | 408.04 | 50.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.55 | 53.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 223.88 us | 0 | 9261.98 | 2.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 234.69 us | 0 | 8835.52 | 2.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.81 ms | 2 | 431.45 | 48.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.47 | 48.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.11 ms | 2 | 406.14 | 51.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 451.55 | 45.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.47 | 48.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.08 ms | 2 | 408.48 | 50.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 55.20 us | 0 | 37562.50 | 552.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 54.50 us | 0 | 38048.40 | 545.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 156.70 us | 0 | 13232.68 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 231.87 us | 0 | 8942.94 | 2.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 189.65 us | 0 | 10934.11 | 1.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 147.76 us | 0 | 14033.57 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 432.33 us | 0 | 4796.37 | 4.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 499.14 us | 0 | 4154.38 | 4.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.59 ms | 0 | 1302.31 | 15.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1271.99 | 16.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1072.07 | 19.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1063.83 | 19.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1181.15 | 17.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.82 ms | 0 | 1139.01 | 18.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.12 ms | 1 | 980.23 | 21.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.16 ms | 1 | 959.44 | 21.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 71.83 us | 0 | 28868.16 | 718.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 60.42 us | 0 | 34319.76 | 604.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 231.33 us | 0 | 8963.78 | 2.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 154.10 us | 0 | 13455.76 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 176.63 us | 0 | 11739.53 | 1.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 217.91 us | 0 | 9515.72 | 2.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 294.61 us | 0 | 7038.55 | 2.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 335.67 us | 0 | 6177.57 | 3.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
