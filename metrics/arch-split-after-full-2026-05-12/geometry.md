# Eidos geometry Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.25 ms | 3 | 332.02 | 62.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.08 | 62.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.52 | 63.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.44 | 62.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 7.33 ms | 3 | 282.99 | 73.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.39 | 63.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.13 ms | 2 | 338.53 | 61.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.60 | 61.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 139.12 us | 0 | 14905.55 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 137.54 us | 0 | 15075.79 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.83 | 53.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.21 | 53.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.57 | 49.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 385.86 | 53.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.47 | 52.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.18 ms | 2 | 400.29 | 51.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 173.21 us | 0 | 11971.53 | 1.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 168.41 us | 0 | 12313.17 | 1.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.24 | 52.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.56 | 50.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.57 | 50.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.34 | 52.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.74 | 53.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.58 | 53.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 76.80 us | 0 | 26999.30 | 768.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 53.40 us | 0 | 38831.46 | 534.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 170.24 us | 0 | 12180.16 | 1.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 141.93 us | 0 | 14609.71 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 145.44 us | 0 | 14257.82 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 147.07 us | 0 | 14099.02 | 1.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 315.31 us | 0 | 6576.47 | 3.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 215.51 us | 0 | 9622.01 | 2.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1443.50 | 14.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.49 ms | 0 | 1393.75 | 14.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.55 ms | 0 | 1336.39 | 15.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1215.14 | 17.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.54 ms | 0 | 1344.96 | 15.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1249.77 | 16.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1216.44 | 17.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.78 ms | 0 | 1162.37 | 17.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 69.11 us | 0 | 30005.21 | 691.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 55.23 us | 0 | 37542.09 | 552.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 202.75 us | 0 | 10227.12 | 2.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 149.88 us | 0 | 13834.61 | 1.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 162.77 us | 0 | 12739.76 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 145.00 us | 0 | 14301.08 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 302.64 us | 0 | 6851.61 | 3.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 228.09 us | 0 | 9091.03 | 2.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 947.99 us | 0 | 2187.37 | 9.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 953.86 us | 0 | 2173.90 | 9.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1833.11 | 11.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2025.68 | 10.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.10 ms | 0 | 1878.02 | 11.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2060.56 | 10.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.14 ms | 0 | 1811.23 | 11.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1827.43 | 11.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.15 ms | 2 | 337.41 | 61.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.14 ms | 2 | 337.68 | 61.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.29 ms | 3 | 329.69 | 62.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.34 ms | 3 | 327.23 | 63.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.29 ms | 3 | 329.52 | 62.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.28 ms | 3 | 330.14 | 62.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.23 ms | 3 | 332.75 | 62.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.14 ms | 2 | 337.76 | 61.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 146.18 us | 0 | 14185.64 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 138.30 us | 0 | 14993.17 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.43 | 52.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.40 | 52.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.87 | 52.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.73 | 52.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.32 | 53.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.80 | 53.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 205.01 us | 0 | 10114.73 | 2.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 151.59 us | 0 | 13679.00 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.41 ms | 2 | 383.39 | 54.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.51 ms | 2 | 376.38 | 55.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.53 ms | 2 | 374.84 | 55.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.55 ms | 2 | 373.62 | 55.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.43 ms | 2 | 382.23 | 54.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 386.06 | 53.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 61.09 us | 0 | 33946.14 | 610.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.59 us | 0 | 39429.55 | 525.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 270.05 us | 0 | 7678.69 | 2.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 146.01 us | 0 | 14201.38 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 161.87 us | 0 | 12810.36 | 1.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 155.00 us | 0 | 13378.50 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 314.74 us | 0 | 6588.25 | 3.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 198.23 us | 0 | 10460.37 | 1.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1452.32 | 14.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.41 ms | 0 | 1466.77 | 14.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1251.43 | 16.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1268.73 | 16.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1248.63 | 16.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.56 ms | 0 | 1331.36 | 15.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1171.39 | 17.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1169.61 | 17.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 52.73 us | 0 | 39321.88 | 527.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 51.19 us | 0 | 40507.91 | 511.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 185.21 us | 0 | 11195.88 | 1.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 154.33 us | 0 | 13436.06 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 192.65 us | 0 | 10763.45 | 1.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 166.38 us | 0 | 12463.41 | 1.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 294.83 us | 0 | 7033.18 | 2.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 307.82 us | 0 | 6736.43 | 3.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 984.28 us | 0 | 2106.71 | 9.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 954.60 us | 0 | 2172.23 | 9.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1938.59 | 10.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.09 ms | 0 | 1899.69 | 10.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2034.95 | 10.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.09 ms | 0 | 1907.40 | 10.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1844.74 | 11.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1836.38 | 11.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 335.83 | 61.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.21 ms | 2 | 333.76 | 62.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.39 ms | 3 | 324.56 | 63.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.37 ms | 3 | 325.50 | 63.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.69 | 63.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.29 ms | 3 | 329.54 | 62.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.49 | 61.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.29 | 61.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 139.41 us | 0 | 14874.43 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 143.37 us | 0 | 14463.68 | 1.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.11 | 52.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.14 | 53.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.65 | 53.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.16 | 53.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.23 ms | 2 | 396.56 | 52.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.41 | 52.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 167.17 us | 0 | 12404.44 | 1.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 153.44 us | 0 | 13514.17 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.35 | 53.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.35 | 53.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.43 | 52.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.09 | 53.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.95 | 53.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.41 ms | 2 | 383.52 | 54.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54.90 us | 0 | 37773.93 | 548.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 50.77 us | 0 | 40846.24 | 507.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 159.56 us | 0 | 12995.82 | 1.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 203.99 us | 0 | 10165.45 | 2.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 189.87 us | 0 | 10921.39 | 1.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 190.81 us | 0 | 10867.58 | 1.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 321.11 us | 0 | 6457.60 | 3.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 273.73 us | 0 | 7575.43 | 2.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.46 ms | 0 | 1423.27 | 14.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1483.16 | 13.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1192.23 | 17.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.60 ms | 0 | 1293.53 | 16.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1260.06 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1273.65 | 16.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1204.17 | 17.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1182.73 | 17.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 74.51 us | 0 | 27829.82 | 745.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 59.54 us | 0 | 34827.01 | 595.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 201.98 us | 0 | 10266.41 | 2.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 252.17 us | 0 | 8223.02 | 2.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 191.50 us | 0 | 10828.42 | 1.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 154.32 us | 0 | 13436.58 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 210.30 us | 0 | 9860.06 | 2.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 184.94 us | 0 | 11211.98 | 1.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 925.72 us | 0 | 2239.99 | 9.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 921.38 us | 0 | 2250.54 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2051.07 | 10.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.03 ms | 0 | 2014.62 | 10.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.03 ms | 0 | 2009.41 | 10.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2060.31 | 10.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.14 ms | 0 | 1823.79 | 11.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1781.10 | 11.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 335.20 | 61.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.31 | 62.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.30 ms | 3 | 329.40 | 62.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.64 | 63.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.28 ms | 3 | 330.38 | 62.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.24 | 62.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 335.05 | 61.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.52 | 61.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 137.83 us | 0 | 15044.95 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 141.26 us | 0 | 14678.80 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.36 | 53.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.89 | 48.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.22 ms | 2 | 397.06 | 52.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.27 | 52.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.55 | 49.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.97 ms | 2 | 417.57 | 49.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 156.82 us | 0 | 13222.63 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 166.65 us | 0 | 12442.62 | 1.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 425.69 | 48.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.42 ms | 2 | 382.62 | 54.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.41 ms | 2 | 383.58 | 54.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.03 | 53.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.23 ms | 2 | 396.20 | 52.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.80 | 52.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 56.29 us | 0 | 36839.77 | 562.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 56.62 us | 0 | 36623.10 | 566.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 223.54 us | 0 | 9276.23 | 2.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 186.83 us | 0 | 11098.62 | 1.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 144.45 us | 0 | 14354.84 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 250.22 us | 0 | 8287.27 | 2.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 215.43 us | 0 | 9625.49 | 2.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 248.28 us | 0 | 8351.73 | 2.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.39 ms | 0 | 1488.59 | 13.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1455.18 | 14.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1318.55 | 15.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1213.33 | 17.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1220.84 | 16.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1184.84 | 17.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1067.39 | 19.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1204.78 | 17.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 67.49 us | 0 | 30726.37 | 674.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 59.23 us | 0 | 35006.92 | 592.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 146.32 us | 0 | 14171.39 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 181.56 us | 0 | 11420.70 | 1.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 193.62 us | 0 | 10709.69 | 1.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 161.20 us | 0 | 12863.20 | 1.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 244.82 us | 0 | 8469.72 | 2.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 267.88 us | 0 | 7740.84 | 2.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 967.04 us | 0 | 2144.28 | 9.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 934.07 us | 0 | 2219.95 | 9.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.09 ms | 0 | 1909.04 | 10.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1982.74 | 10.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1980.52 | 10.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2043.81 | 10.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1809.88 | 11.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.22 ms | 0 | 1697.53 | 12.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.16 ms | 2 | 336.80 | 61.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 336.25 | 61.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.23 ms | 3 | 332.60 | 62.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.42 ms | 3 | 322.90 | 64.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.28 ms | 3 | 330.11 | 62.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.34 ms | 3 | 327.18 | 63.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 334.99 | 61.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.23 ms | 3 | 332.58 | 62.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 140.13 us | 0 | 14797.69 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 137.51 us | 0 | 15079.41 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.14 | 52.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.31 | 52.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.67 | 53.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 385.84 | 53.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 390.00 | 53.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.91 | 53.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 155.24 us | 0 | 13357.47 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 180.78 us | 0 | 11470.61 | 1.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.12 | 53.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.35 | 53.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.50 | 52.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.49 | 53.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.60 | 52.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 386.21 | 53.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 53.79 us | 0 | 38547.05 | 537.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 51.51 us | 0 | 40259.39 | 515.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 147.58 us | 0 | 14050.40 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 134.48 us | 0 | 15419.28 | 1.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 261.64 us | 0 | 7925.39 | 2.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 127.74 us | 0 | 16232.72 | 1.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 298.31 us | 0 | 6951.23 | 2.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 226.21 us | 0 | 9166.78 | 2.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1483.00 | 13.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1443.91 | 14.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1322.43 | 15.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1221.91 | 16.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.60 ms | 0 | 1299.17 | 15.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.59 ms | 0 | 1300.80 | 15.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.81 ms | 0 | 1146.16 | 18.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1112.09 | 18.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 67.89 us | 0 | 30541.28 | 678.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 56.24 us | 0 | 36873.18 | 562.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 229.51 us | 0 | 9034.98 | 2.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 201.66 us | 0 | 10282.50 | 2.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 178.96 us | 0 | 11587.01 | 1.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 191.69 us | 0 | 10817.75 | 1.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 215.72 us | 0 | 9612.28 | 2.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 310.64 us | 0 | 6675.19 | 3.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 926.84 us | 0 | 2237.27 | 9.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 926.38 us | 0 | 2238.38 | 9.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1874.65 | 11.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 999.92 us | 0 | 2073.77 | 10.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1973.94 | 10.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2047.57 | 10.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1685.94 | 12.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.14 ms | 0 | 1818.51 | 11.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.70 | 61.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.30 ms | 3 | 329.28 | 62.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.32 ms | 3 | 328.24 | 63.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.35 ms | 3 | 326.71 | 63.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.25 ms | 3 | 331.64 | 62.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.38 ms | 3 | 325.08 | 63.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.32 ms | 3 | 328.36 | 63.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.32 ms | 3 | 327.93 | 63.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 138.36 us | 0 | 14987.10 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 136.50 us | 0 | 15191.77 | 1.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.43 ms | 2 | 381.66 | 54.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 387.18 | 53.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.97 | 52.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.30 | 52.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.90 | 52.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.74 | 52.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 154.07 us | 0 | 13458.90 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 149.92 us | 0 | 13831.75 | 1.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.32 | 53.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 386.25 | 53.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 388.78 | 53.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.87 | 53.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.26 | 53.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.92 ms | 2 | 421.12 | 49.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54.70 us | 0 | 37909.29 | 547.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 51.43 us | 0 | 40315.74 | 514.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 145.40 us | 0 | 14260.96 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 129.79 us | 0 | 15975.96 | 1.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 138.88 us | 0 | 14931.31 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 155.71 us | 0 | 13317.49 | 1.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 210.66 us | 0 | 9843.35 | 2.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 238.91 us | 0 | 8679.56 | 2.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1476.84 | 14.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1480.02 | 14.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1246.93 | 16.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.53 ms | 0 | 1358.22 | 15.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1234.26 | 16.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.59 ms | 0 | 1306.86 | 15.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.84 ms | 0 | 1127.72 | 18.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1214.69 | 17.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54.85 us | 0 | 37802.17 | 548.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 59.42 us | 0 | 34896.75 | 594.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 215.97 us | 0 | 9601.42 | 2.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 184.56 us | 0 | 11235.61 | 1.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 168.33 us | 0 | 12318.66 | 1.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 209.70 us | 0 | 9888.22 | 2.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 294.96 us | 0 | 7030.15 | 2.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 192.11 us | 0 | 10793.87 | 1.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 952.71 us | 0 | 2176.53 | 9.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 923.86 us | 0 | 2244.49 | 9.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.03 ms | 0 | 2019.93 | 10.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.00 ms | 0 | 2067.00 | 10.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1929.77 | 10.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 999.77 us | 0 | 2074.08 | 10.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1680.58 | 12.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.22 ms | 0 | 1693.39 | 12.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.23 ms | 3 | 332.67 | 62.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.84 | 63.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.28 ms | 3 | 330.23 | 62.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.30 ms | 3 | 329.15 | 63.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 335.05 | 61.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.28 ms | 3 | 330.34 | 62.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.08 ms | 2 | 340.88 | 60.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.36 | 61.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 137.59 us | 0 | 15071.08 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 136.49 us | 0 | 15192.77 | 1.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.23 | 53.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.03 | 53.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.55 | 53.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.49 | 52.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.64 | 52.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.09 | 53.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 196.11 us | 0 | 10573.55 | 1.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 151.23 us | 0 | 13711.84 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.94 | 52.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.15 ms | 2 | 402.71 | 51.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.22 | 53.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.08 | 53.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.34 | 50.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 418.16 | 49.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54.29 us | 0 | 38194.88 | 542.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 50.67 us | 0 | 40926.05 | 506.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 189.44 us | 0 | 10945.71 | 1.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 160.20 us | 0 | 12943.82 | 1.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 139.66 us | 0 | 14847.38 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 276.90 us | 0 | 7488.54 | 2.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 315.35 us | 0 | 6575.47 | 3.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 240.53 us | 0 | 8620.82 | 2.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1477.96 | 14.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.46 ms | 0 | 1421.91 | 14.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.56 ms | 0 | 1332.85 | 15.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1178.52 | 17.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.58 ms | 0 | 1313.29 | 15.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1232.12 | 16.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1183.15 | 17.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1187.94 | 17.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 66.08 us | 0 | 31382.52 | 660.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 54.42 us | 0 | 38100.84 | 544.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 184.43 us | 0 | 11243.11 | 1.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 141.78 us | 0 | 14625.48 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 179.29 us | 0 | 11565.75 | 1.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 169.98 us | 0 | 12198.80 | 1.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 326.21 us | 0 | 6356.56 | 3.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 203.64 us | 0 | 10182.73 | 2.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 958.13 us | 0 | 2164.21 | 9.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 957.01 us | 0 | 2166.75 | 9.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.00 ms | 0 | 2073.31 | 10.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2038.10 | 10.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 995.02 us | 0 | 2083.98 | 9.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.03 ms | 0 | 2015.58 | 10.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1854.26 | 11.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.09 ms | 0 | 1894.21 | 10.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
