# Eidos geometry Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.30 ms | 3 | 328.97 | 63.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.12 ms | 2 | 338.57 | 61.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.23 ms | 3 | 333.01 | 62.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.40 | 62.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.25 ms | 3 | 331.81 | 62.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.27 ms | 3 | 330.69 | 62.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.03 ms | 2 | 343.65 | 60.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.16 ms | 2 | 336.87 | 61.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 140.53 us | 0 | 14756.09 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 144.95 us | 0 | 14305.62 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.92 ms | 2 | 421.17 | 49.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.42 | 53.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.28 | 49.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.93 | 53.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.56 | 53.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.37 | 48.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 173.41 us | 0 | 11957.79 | 1.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 153.88 us | 0 | 13475.61 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.23 | 53.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 386.38 | 53.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.46 | 52.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.35 | 53.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 418.15 | 49.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 383.65 | 54.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 81.77 us | 0 | 25359.86 | 817.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.71 us | 0 | 39337.54 | 527.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 209.31 us | 0 | 9906.88 | 2.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 226.83 us | 0 | 9141.49 | 2.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 175.46 us | 0 | 11818.08 | 1.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 151.13 us | 0 | 13720.91 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 186.20 us | 0 | 11136.47 | 1.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 207.42 us | 0 | 9997.06 | 2.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.41 ms | 0 | 1471.20 | 14.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1441.35 | 14.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.59 ms | 0 | 1303.15 | 15.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1317.49 | 15.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1193.89 | 17.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.60 ms | 0 | 1298.91 | 15.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1188.14 | 17.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1206.71 | 17.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 80.91 us | 0 | 25629.74 | 809.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 72.39 us | 0 | 28645.24 | 723.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 218.15 us | 0 | 9505.47 | 2.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 132.14 us | 0 | 15692.45 | 1.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 200.90 us | 0 | 10321.45 | 2.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 150.00 us | 0 | 13824.18 | 1.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 239.21 us | 0 | 8668.61 | 2.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 266.09 us | 0 | 7792.79 | 2.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 963.07 us | 0 | 2153.11 | 9.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 946.28 us | 0 | 2191.33 | 9.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2033.67 | 10.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1980.91 | 10.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.00 ms | 0 | 2069.97 | 10.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.04 ms | 0 | 1987.22 | 10.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.08 ms | 0 | 1916.91 | 10.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1781.55 | 11.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.10 ms | 2 | 339.80 | 61.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.27 ms | 3 | 330.56 | 62.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.32 ms | 3 | 328.20 | 63.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.12 ms | 2 | 338.99 | 61.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.22 ms | 3 | 333.31 | 62.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.27 ms | 3 | 330.60 | 62.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 336.12 | 61.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.22 | 62.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 143.91 us | 0 | 14409.21 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 141.94 us | 0 | 14608.89 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.41 | 53.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.13 | 53.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.01 | 53.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 425.66 | 48.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 419.20 | 49.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.43 ms | 2 | 382.08 | 54.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 185.89 us | 0 | 11154.98 | 1.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 150.91 us | 0 | 13741.00 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.12 | 53.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.41 ms | 2 | 383.52 | 54.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.35 | 53.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.60 | 53.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 388.96 | 53.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 383.78 | 54.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 61.38 us | 0 | 33784.64 | 613.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 53.22 us | 0 | 38960.60 | 532.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 153.97 us | 0 | 13467.30 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 186.02 us | 0 | 11147.13 | 1.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 239.34 us | 0 | 8663.90 | 2.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 217.98 us | 0 | 9512.80 | 2.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 260.41 us | 0 | 7962.71 | 2.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 232.12 us | 0 | 8933.16 | 2.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1457.42 | 14.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1459.43 | 14.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1317.60 | 15.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1204.78 | 17.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.04 | 16.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1248.77 | 16.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1073.07 | 19.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.85 ms | 0 | 1119.10 | 18.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 85.82 us | 0 | 24161.36 | 858.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 72.31 us | 0 | 28676.93 | 723.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 200.37 us | 0 | 10348.65 | 2.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 198.45 us | 0 | 10448.93 | 1.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 178.65 us | 0 | 11606.86 | 1.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 207.58 us | 0 | 9989.31 | 2.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 302.79 us | 0 | 6848.33 | 3.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 259.15 us | 0 | 8001.61 | 2.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 930.91 us | 0 | 2227.50 | 9.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 920.73 us | 0 | 2252.12 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1959.11 | 10.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 999.96 us | 0 | 2073.68 | 10.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.09 ms | 0 | 1898.78 | 10.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2028.67 | 10.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1682.75 | 12.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.18 ms | 0 | 1759.75 | 11.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.12 ms | 2 | 338.57 | 61.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.28 ms | 3 | 329.94 | 62.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.33 ms | 3 | 327.63 | 63.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.26 ms | 3 | 331.31 | 62.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.22 ms | 3 | 333.14 | 62.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 334.78 | 61.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.08 ms | 2 | 341.24 | 60.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.52 | 61.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 144.05 us | 0 | 14395.30 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 140.51 us | 0 | 14757.56 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 383.97 | 54.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.75 | 53.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.41 | 52.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.76 | 53.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.87 | 49.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.79 | 48.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 161.28 us | 0 | 12857.38 | 1.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 158.51 us | 0 | 13081.58 | 1.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.30 | 52.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 425.35 | 48.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.99 ms | 2 | 415.75 | 49.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.18 | 52.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.41 ms | 2 | 383.53 | 54.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.42 ms | 2 | 382.90 | 54.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 57.70 us | 0 | 35935.12 | 577.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.91 us | 0 | 39191.82 | 529.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 155.73 us | 0 | 13315.35 | 1.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 187.52 us | 0 | 11058.08 | 1.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 136.90 us | 0 | 15146.38 | 1.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 185.46 us | 0 | 11180.73 | 1.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 323.65 us | 0 | 6406.98 | 3.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 213.78 us | 0 | 9699.78 | 2.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.45 ms | 0 | 1432.51 | 14.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.45 ms | 0 | 1429.22 | 14.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.61 ms | 0 | 1291.04 | 16.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.83 ms | 0 | 1132.27 | 18.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.29 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1252.42 | 16.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1234.43 | 16.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1012.81 | 20.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 56.03 us | 0 | 37009.41 | 560.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 54.27 us | 0 | 38211.77 | 542.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 172.72 us | 0 | 12005.28 | 1.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 162.74 us | 0 | 12741.64 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 153.28 us | 0 | 13527.83 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 157.67 us | 0 | 13151.69 | 1.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 312.94 us | 0 | 6626.08 | 3.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 241.27 us | 0 | 8594.45 | 2.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 924.30 us | 0 | 2243.43 | 9.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 935.51 us | 0 | 2216.54 | 9.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2045.69 | 10.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1955.70 | 10.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2049.39 | 10.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2030.48 | 10.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.08 ms | 0 | 1912.76 | 10.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1852.61 | 11.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.39 | 62.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.16 ms | 2 | 336.71 | 61.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.26 ms | 3 | 331.44 | 62.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.37 ms | 3 | 325.74 | 63.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.26 ms | 3 | 331.35 | 62.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.25 ms | 3 | 331.69 | 62.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.09 ms | 2 | 340.64 | 60.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.27 ms | 3 | 330.49 | 62.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 138.78 us | 0 | 14942.17 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 139.07 us | 0 | 14909.94 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.32 | 52.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.26 ms | 2 | 394.25 | 52.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.28 | 48.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.15 ms | 2 | 402.87 | 51.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 426.12 | 48.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.77 | 50.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 175.17 us | 0 | 11837.51 | 1.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 166.43 us | 0 | 12459.52 | 1.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.26 ms | 2 | 394.12 | 52.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.08 ms | 2 | 408.18 | 50.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.62 | 48.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.38 | 49.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.08 | 53.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.34 | 53.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 60.29 us | 0 | 34391.48 | 602.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.90 us | 0 | 39197.01 | 529.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 169.86 us | 0 | 12207.84 | 1.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 201.88 us | 0 | 10271.45 | 2.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 148.78 us | 0 | 13937.17 | 1.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 170.56 us | 0 | 12157.67 | 1.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 206.66 us | 0 | 10033.97 | 2.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 261.76 us | 0 | 7921.85 | 2.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1455.86 | 14.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.38 ms | 0 | 1501.28 | 13.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1174.48 | 17.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.62 ms | 0 | 1279.31 | 16.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1268.20 | 16.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1317.07 | 15.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1063.60 | 19.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1044.69 | 19.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 55.83 us | 0 | 37139.99 | 558.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 55.34 us | 0 | 37473.57 | 553.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 170.75 us | 0 | 12144.28 | 1.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 161.55 us | 0 | 12835.50 | 1.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 168.34 us | 0 | 12317.64 | 1.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 188.25 us | 0 | 11015.02 | 1.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 319.93 us | 0 | 6481.38 | 3.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 265.81 us | 0 | 7801.12 | 2.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 926.24 us | 0 | 2238.73 | 9.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 921.14 us | 0 | 2251.11 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1948.87 | 10.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2042.75 | 10.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1951.89 | 10.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2056.24 | 10.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1731.48 | 11.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.10 ms | 0 | 1885.01 | 11.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 335.81 | 61.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.12 ms | 2 | 338.67 | 61.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.73 | 63.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.27 ms | 3 | 330.84 | 62.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.23 ms | 3 | 332.63 | 62.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.27 | 62.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 336.22 | 61.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.35 ms | 3 | 326.75 | 63.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 141.92 us | 0 | 14611.25 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 141.50 us | 0 | 14653.90 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 386.41 | 53.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 387.04 | 53.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.33 | 48.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.47 | 53.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.87 | 52.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.40 | 52.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 183.81 us | 0 | 11281.52 | 1.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 150.84 us | 0 | 13746.56 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.26 | 53.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.73 | 53.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 390.09 | 53.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.63 | 53.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.26 | 53.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.66 | 53.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 63.89 us | 0 | 32454.26 | 638.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 55.11 us | 0 | 37625.20 | 551.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 215.91 us | 0 | 9604.05 | 2.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 149.68 us | 0 | 13853.65 | 1.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 176.09 us | 0 | 11776.06 | 1.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 156.92 us | 0 | 13214.71 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 317.92 us | 0 | 6522.38 | 3.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 253.51 us | 0 | 8179.69 | 2.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1475.98 | 14.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1455.79 | 14.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1201.33 | 17.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1323.19 | 15.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1255.40 | 16.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.56 ms | 0 | 1330.06 | 15.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1038.32 | 19.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1171.97 | 17.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 56.73 us | 0 | 36552.73 | 567.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 58.21 us | 0 | 35622.13 | 582.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 236.53 us | 0 | 8766.68 | 2.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 132.35 us | 0 | 15667.07 | 1.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 181.62 us | 0 | 11416.99 | 1.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 284.25 us | 0 | 7294.94 | 2.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 196.27 us | 0 | 10564.93 | 1.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 270.28 us | 0 | 7672.16 | 2.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 931.23 us | 0 | 2226.73 | 9.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 926.53 us | 0 | 2238.03 | 9.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2061.56 | 10.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1962.67 | 10.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1975.43 | 10.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1957.50 | 10.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.18 ms | 0 | 1756.74 | 11.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1850.38 | 11.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.21 ms | 2 | 334.01 | 62.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 336.19 | 61.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.77 | 63.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.33 ms | 3 | 327.46 | 63.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.53 ms | 3 | 317.73 | 65.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.50 ms | 3 | 318.79 | 65.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.43 ms | 3 | 322.55 | 64.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.29 ms | 3 | 329.81 | 62.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 178.77 us | 0 | 11599.13 | 1.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 143.78 us | 0 | 14422.03 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.03 ms | 2 | 412.03 | 50.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 418.88 | 49.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 386.24 | 53.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.57 | 53.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.19 | 53.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.65 | 53.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 158.61 us | 0 | 13073.82 | 1.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 153.11 us | 0 | 13543.12 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.44 | 48.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.70 | 48.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.88 | 49.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.97 ms | 2 | 417.19 | 49.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 426.06 | 48.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.39 | 49.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 58.69 us | 0 | 35328.99 | 586.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 53.07 us | 0 | 39069.98 | 530.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 150.41 us | 0 | 13786.32 | 1.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 139.28 us | 0 | 14887.78 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 195.40 us | 0 | 10612.19 | 1.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 238.44 us | 0 | 8696.49 | 2.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 231.50 us | 0 | 8957.39 | 2.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 307.39 us | 0 | 6745.78 | 3.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.46 ms | 0 | 1419.08 | 14.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1458.13 | 14.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.56 ms | 0 | 1328.19 | 15.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1254.25 | 16.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.54 ms | 0 | 1347.79 | 15.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.60 ms | 0 | 1294.39 | 16.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1229.61 | 16.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1186.72 | 17.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 89.51 us | 0 | 23166.90 | 895.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 53.44 us | 0 | 38803.12 | 534.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 159.82 us | 0 | 12974.27 | 1.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 155.45 us | 0 | 13338.99 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 131.66 us | 0 | 15750.26 | 1.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 177.97 us | 0 | 11651.34 | 1.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 229.38 us | 0 | 9040.14 | 2.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 260.86 us | 0 | 7949.12 | 2.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 929.63 us | 0 | 2230.57 | 9.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 920.51 us | 0 | 2252.66 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.00 ms | 0 | 2069.94 | 10.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1831.46 | 11.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.14 ms | 0 | 1826.45 | 11.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1943.92 | 10.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1772.62 | 11.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1871.60 | 11.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.15 ms | 2 | 337.40 | 61.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.53 | 62.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.36 ms | 3 | 326.11 | 63.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.23 ms | 3 | 332.76 | 62.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.28 ms | 3 | 330.44 | 62.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.29 ms | 3 | 329.54 | 62.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.10 ms | 2 | 340.12 | 60.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.15 ms | 2 | 337.28 | 61.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 150.31 us | 0 | 13795.21 | 1.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 139.13 us | 0 | 14904.37 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.76 ms | 2 | 359.89 | 57.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.90 ms | 2 | 351.75 | 58.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.86 ms | 2 | 354.09 | 58.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 424.70 | 48.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.14 ms | 2 | 403.42 | 51.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 425.78 | 48.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 153.54 us | 0 | 13505.19 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 148.09 us | 0 | 14001.92 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.65 | 53.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.57 | 53.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.30 | 53.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.39 | 52.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.09 | 53.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.68 | 53.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 56.30 us | 0 | 36830.61 | 563.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 51.78 us | 0 | 40044.03 | 517.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 137.00 us | 0 | 15135.88 | 1.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 137.06 us | 0 | 15128.81 | 1.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 139.67 us | 0 | 14846.32 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 191.38 us | 0 | 10835.16 | 1.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 336.56 us | 0 | 6161.20 | 3.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 282.87 us | 0 | 7330.58 | 2.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.41 ms | 0 | 1473.83 | 14.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.39 ms | 0 | 1494.33 | 13.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.62 ms | 0 | 1277.01 | 16.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1317.82 | 15.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1251.71 | 16.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1323.58 | 15.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.82 ms | 0 | 1137.85 | 18.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1061.09 | 19.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 68.16 us | 0 | 30422.98 | 681.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 56.23 us | 0 | 36874.49 | 562.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 157.49 us | 0 | 13166.55 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 202.41 us | 0 | 10244.81 | 2.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 181.19 us | 0 | 11444.15 | 1.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 193.63 us | 0 | 10709.03 | 1.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 269.10 us | 0 | 7705.69 | 2.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 260.02 us | 0 | 7974.68 | 2.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 947.97 us | 0 | 2187.42 | 9.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 920.70 us | 0 | 2252.20 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.04 ms | 0 | 1996.90 | 10.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 995.28 us | 0 | 2083.43 | 9.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.03 ms | 0 | 2015.81 | 10.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.10 ms | 0 | 1880.41 | 11.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1729.58 | 11.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1932.88 | 10.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
