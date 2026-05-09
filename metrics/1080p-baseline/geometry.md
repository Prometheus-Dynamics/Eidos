# Eidos geometry Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 5 | 6.05 ms | 2 | 342.98 | 30.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 5 | 6.09 ms | 2 | 340.60 | 30.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 5 | 6.18 ms | 2 | 335.71 | 30.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 5 | 6.18 ms | 2 | 335.31 | 30.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 5 | 6.22 ms | 2 | 333.46 | 31.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 5 | 6.38 ms | 3 | 324.92 | 31.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 5 | 6.22 ms | 2 | 333.49 | 31.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 5 | 6.27 ms | 3 | 330.90 | 31.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 5 | 142.91 us | 0 | 14510.24 | 714.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 5 | 138.63 us | 0 | 14958.02 | 693.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 5.20 ms | 2 | 399.02 | 25.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 4.91 ms | 2 | 422.31 | 24.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 5.07 ms | 2 | 409.08 | 25.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 5.40 ms | 2 | 384.03 | 27.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 5.34 ms | 2 | 388.19 | 26.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 5.33 ms | 2 | 388.94 | 26.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 5 | 157.79 us | 0 | 13141.85 | 788.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 5 | 150.97 us | 0 | 13735.54 | 754.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 5.44 ms | 2 | 381.06 | 27.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 5.34 ms | 2 | 388.53 | 26.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 5.36 ms | 2 | 386.77 | 26.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 5.37 ms | 2 | 386.07 | 26.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 5.39 ms | 2 | 384.99 | 26.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 5.43 ms | 2 | 381.97 | 27.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 5 | 65.31 us | 0 | 31752.06 | 326.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 5 | 61.11 us | 0 | 33932.81 | 305.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 213.78 us | 0 | 9699.92 | 1.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 286.16 us | 0 | 7246.25 | 1.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 235.51 us | 0 | 8804.76 | 1.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 209.43 us | 0 | 9901.02 | 1.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 334.15 us | 0 | 6205.67 | 1.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 311.58 us | 0 | 6655.16 | 1.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 5 | 38.04 ms | 18 | 54.52 | 190.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 5 | 38.74 ms | 18 | 53.53 | 193.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 39.10 ms | 18 | 53.04 | 195.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 38.22 ms | 18 | 54.25 | 191.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 38.72 ms | 18 | 53.56 | 193.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 38.37 ms | 18 | 54.04 | 191.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 37.81 ms | 18 | 54.84 | 189.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 37.98 ms | 18 | 54.60 | 189.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 5 | 39.28 ms | 18 | 52.79 | 196.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 5 | 39.10 ms | 18 | 53.03 | 195.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 39.94 ms | 19 | 51.92 | 199.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 39.60 ms | 19 | 52.36 | 198.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 39.72 ms | 19 | 52.20 | 198.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 39.64 ms | 19 | 52.32 | 198.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 39.23 ms | 18 | 52.85 | 196.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 38.39 ms | 18 | 54.02 | 191.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
