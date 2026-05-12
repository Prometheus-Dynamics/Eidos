# Eidos geometry Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.37 | 63.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.43 ms | 3 | 322.64 | 64.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.41 ms | 3 | 323.38 | 64.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.45 ms | 3 | 321.54 | 64.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.40 ms | 3 | 323.91 | 64.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.44 ms | 3 | 321.89 | 64.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.77 ms | 3 | 306.39 | 67.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.59 ms | 3 | 314.79 | 65.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 155.04 us | 0 | 13374.61 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 139.83 us | 0 | 14829.33 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.55 ms | 2 | 373.74 | 55.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.45 ms | 2 | 380.67 | 54.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.45 ms | 2 | 380.48 | 54.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.51 ms | 2 | 376.23 | 55.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.52 ms | 2 | 375.56 | 55.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.51 ms | 2 | 376.05 | 55.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 158.64 us | 0 | 13071.35 | 1.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 167.95 us | 0 | 12346.53 | 1.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.56 ms | 2 | 372.68 | 55.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.51 ms | 2 | 376.01 | 55.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.48 ms | 2 | 378.18 | 54.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.53 ms | 2 | 374.81 | 55.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.51 ms | 2 | 376.20 | 55.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.55 ms | 2 | 373.81 | 55.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 74.71 us | 0 | 27756.81 | 747.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 73.62 us | 0 | 28166.64 | 736.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 156.62 us | 0 | 13239.27 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 168.07 us | 0 | 12337.72 | 1.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 202.52 us | 0 | 10238.84 | 2.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 199.36 us | 0 | 10401.08 | 1.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 286.92 us | 0 | 7227.15 | 2.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 325.95 us | 0 | 6361.75 | 3.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.50 ms | 0 | 1385.60 | 14.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.48 ms | 0 | 1399.61 | 14.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1091.21 | 19.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.84 ms | 0 | 1129.46 | 18.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1217.41 | 17.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1207.01 | 17.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.19 ms | 1 | 944.79 | 21.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1029.97 | 20.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 68.22 us | 0 | 30395.78 | 682.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 53.03 us | 0 | 39103.13 | 530.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 242.86 us | 0 | 8538.36 | 2.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 167.82 us | 0 | 12356.24 | 1.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 163.47 us | 0 | 12684.74 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 164.86 us | 0 | 12577.87 | 1.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 389.92 us | 0 | 5318.00 | 3.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 441.03 us | 0 | 4701.72 | 4.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
