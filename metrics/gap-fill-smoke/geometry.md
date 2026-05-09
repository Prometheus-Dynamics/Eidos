# Eidos geometry Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 32x32 | 1 | 4.04 us | 3 | 253.47 | 4.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 32x32 | 1 | 3.55 us | 3 | 288.45 | 3.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 32x32 | 1 | 3.64 us | 3 | 281.32 | 3.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 32x32 | 1 | 3.71 us | 3 | 276.01 | 3.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 32x32 | 1 | 3.75 us | 3 | 273.07 | 3.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 32x32 | 1 | 3.63 us | 3 | 282.09 | 3.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 32x32 | 1 | 3.56 us | 3 | 287.64 | 3.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 32x32 | 1 | 3.58 us | 3 | 286.03 | 3.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 32x32 | 1 | 1.33 us | 1 | 769.92 | 1.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 32x32 | 1 | 950 ns | 0 | 1077.89 | 950 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 32x32 | 1 | 3.50 us | 3 | 292.57 | 3.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 3.43 us | 3 | 298.54 | 3.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 3.39 us | 3 | 302.06 | 3.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 32x32 | 1 | 3.38 us | 3 | 302.96 | 3.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 32x32 | 1 | 3.41 us | 3 | 300.29 | 3.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 32x32 | 1 | 3.37 us | 3 | 303.86 | 3.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 32x32 | 1 | 1.28 us | 1 | 800.00 | 1.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 32x32 | 1 | 921 ns | 0 | 1111.83 | 921 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 32x32 | 1 | 3.25 us | 3 | 315.08 | 3.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 3.14 us | 3 | 326.11 | 3.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 3.17 us | 3 | 323.03 | 3.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 32x32 | 1 | 3.12 us | 3 | 328.21 | 3.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 32x32 | 1 | 3.18 us | 3 | 322.01 | 3.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 32x32 | 1 | 3.19 us | 3 | 321.00 | 3.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 32x32 | 1 | 910 ns | 0 | 1125.27 | 910 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 32x32 | 1 | 650 ns | 0 | 1575.38 | 650 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 32x32 | 1 | 750 ns | 0 | 1365.33 | 750 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 680 ns | 0 | 1505.88 | 680 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 720 ns | 0 | 1422.22 | 720 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 32x32 | 1 | 640 ns | 0 | 1600.00 | 640 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 32x32 | 1 | 670 ns | 0 | 1528.36 | 670 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 32x32 | 1 | 700 ns | 0 | 1462.86 | 700 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 32x32 | 1 | 20.34 us | 19 | 50.34 | 20.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 32x32 | 1 | 19.72 us | 19 | 51.93 | 19.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 32x32 | 1 | 19.96 us | 19 | 51.30 | 19.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 19.85 us | 19 | 51.58 | 19.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 19.90 us | 19 | 51.46 | 19.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 32x32 | 1 | 20.06 us | 19 | 51.04 | 20.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 32x32 | 1 | 19.85 us | 19 | 51.59 | 19.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 32x32 | 1 | 19.78 us | 19 | 51.77 | 19.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 32x32 | 1 | 20.44 us | 19 | 50.10 | 20.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 32x32 | 1 | 20.15 us | 19 | 50.82 | 20.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 32x32 | 1 | 20.54 us | 20 | 49.85 | 20.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 20.45 us | 19 | 50.07 | 20.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 20.38 us | 19 | 50.24 | 20.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 32x32 | 1 | 20.34 us | 19 | 50.34 | 20.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 32x32 | 1 | 19.92 us | 19 | 51.41 | 19.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 32x32 | 1 | 19.92 us | 19 | 51.41 | 19.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
