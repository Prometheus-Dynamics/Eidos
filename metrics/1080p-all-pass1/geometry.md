# Eidos geometry Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 5 | 6.09 ms | 2 | 340.45 | 30.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 5 | 6.17 ms | 2 | 335.96 | 30.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 5 | 6.27 ms | 3 | 330.80 | 31.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 5 | 6.23 ms | 3 | 333.04 | 31.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 5 | 6.20 ms | 2 | 334.44 | 31.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 5 | 6.23 ms | 3 | 332.72 | 31.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 5 | 6.11 ms | 2 | 339.65 | 30.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 5 | 6.22 ms | 2 | 333.37 | 31.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 5 | 138.85 us | 0 | 14933.56 | 694.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 5 | 143.16 us | 0 | 14484.19 | 715.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 5.26 ms | 2 | 394.21 | 26.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 5.26 ms | 2 | 393.89 | 26.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 5.40 ms | 2 | 384.23 | 26.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 5.05 ms | 2 | 410.96 | 25.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 4.82 ms | 2 | 429.97 | 24.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 4.82 ms | 2 | 430.55 | 24.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 5 | 165.46 us | 0 | 12532.33 | 827.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 5 | 153.45 us | 0 | 13513.55 | 767.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 4.95 ms | 2 | 419.29 | 24.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 4.83 ms | 2 | 429.31 | 24.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 4.83 ms | 2 | 429.49 | 24.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 4.90 ms | 2 | 423.38 | 24.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 4.84 ms | 2 | 428.81 | 24.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 4.88 ms | 2 | 425.07 | 24.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 5 | 54.28 us | 0 | 38200.51 | 271.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 5 | 52.96 us | 0 | 39152.60 | 264.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 182.84 us | 0 | 11341.31 | 914.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 209.39 us | 0 | 9903.24 | 1.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 170.04 us | 0 | 12194.92 | 850.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 164.35 us | 0 | 12616.67 | 821.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 419.98 us | 0 | 4937.39 | 2.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 284.81 us | 0 | 7280.52 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 5 | 36.98 ms | 17 | 56.07 | 184.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 5 | 37.02 ms | 17 | 56.01 | 185.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 37.23 ms | 17 | 55.69 | 186.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 37.50 ms | 18 | 55.30 | 187.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 37.56 ms | 18 | 55.20 | 187.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 37.37 ms | 18 | 55.49 | 186.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 37.58 ms | 18 | 55.18 | 187.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 36.76 ms | 17 | 56.41 | 183.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 5 | 38.92 ms | 18 | 53.28 | 194.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 5 | 38.51 ms | 18 | 53.85 | 192.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 40.67 ms | 19 | 50.98 | 203.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 39.22 ms | 18 | 52.87 | 196.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 39.38 ms | 18 | 52.66 | 196.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 39.27 ms | 18 | 52.81 | 196.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 38.13 ms | 18 | 54.38 | 190.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 37.98 ms | 18 | 54.59 | 189.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
