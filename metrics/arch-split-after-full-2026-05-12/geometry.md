# Eidos geometry Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.01 ms | 2 | 345.10 | 60.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.04 ms | 2 | 343.19 | 60.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.15 ms | 2 | 337.00 | 61.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.05 ms | 2 | 342.97 | 60.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.30 ms | 3 | 328.90 | 63.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.06 ms | 2 | 342.40 | 60.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.06 ms | 2 | 342.24 | 60.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.04 ms | 2 | 343.35 | 60.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 139.90 us | 0 | 14821.91 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 137.61 us | 0 | 15068.78 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.82 | 49.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.75 | 52.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.77 | 52.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.12 | 53.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.39 ms | 2 | 384.91 | 53.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.57 | 53.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 200.69 us | 0 | 10332.30 | 2.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 155.76 us | 0 | 13313.13 | 1.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.12 ms | 2 | 404.70 | 51.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 390.06 | 53.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.82 | 53.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.88 | 48.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.80 | 53.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 383.78 | 54.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 70.70 us | 0 | 29328.32 | 707.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 55.62 us | 0 | 37278.20 | 556.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 218.88 us | 0 | 9473.90 | 2.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 213.57 us | 0 | 9709.14 | 2.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 146.46 us | 0 | 14157.84 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 150.36 us | 0 | 13790.72 | 1.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 221.94 us | 0 | 9343.23 | 2.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 255.72 us | 0 | 8108.74 | 2.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.46 ms | 0 | 1421.93 | 14.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.39 ms | 0 | 1489.10 | 13.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.62 ms | 0 | 1281.51 | 16.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.59 ms | 0 | 1306.69 | 15.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1272.73 | 16.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1274.81 | 16.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.49 | 19.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1205.26 | 17.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 59.87 us | 0 | 34635.62 | 598.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 56.43 us | 0 | 36744.46 | 564.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 138.60 us | 0 | 14961.47 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 129.34 us | 0 | 16032.29 | 1.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 177.91 us | 0 | 11655.59 | 1.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 200.72 us | 0 | 10330.81 | 2.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 269.02 us | 0 | 7708.06 | 2.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 217.98 us | 0 | 9512.89 | 2.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 920.36 us | 0 | 2253.03 | 9.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 919.46 us | 0 | 2255.25 | 9.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1967.61 | 10.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 998.50 us | 0 | 2076.71 | 9.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.10 ms | 0 | 1888.42 | 10.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2042.95 | 10.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1828.85 | 11.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1942.47 | 10.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 5.99 ms | 2 | 346.41 | 59.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.00 ms | 2 | 345.51 | 60.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.15 ms | 2 | 337.27 | 61.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 334.83 | 61.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.22 ms | 2 | 333.54 | 62.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.21 ms | 2 | 333.71 | 62.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.10 ms | 2 | 339.99 | 60.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.10 ms | 2 | 339.73 | 61.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 147.19 us | 0 | 14088.39 | 1.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 138.35 us | 0 | 14987.86 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.90 | 52.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.88 | 52.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.90 | 52.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.32 | 53.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.13 | 53.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.12 | 53.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 213.69 us | 0 | 9703.69 | 2.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 169.96 us | 0 | 12200.30 | 1.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.26 | 53.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.14 ms | 2 | 403.71 | 51.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.55 | 48.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.07 ms | 2 | 409.30 | 50.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 388.77 | 53.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.04 | 53.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 53.96 us | 0 | 38428.47 | 539.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.39 us | 0 | 39579.32 | 523.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 154.36 us | 0 | 13433.62 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 141.00 us | 0 | 14706.70 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 257.35 us | 0 | 8057.42 | 2.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 205.44 us | 0 | 10093.31 | 2.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 329.42 us | 0 | 6294.62 | 3.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 221.61 us | 0 | 9356.98 | 2.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1446.35 | 14.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.38 ms | 0 | 1502.49 | 13.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1203.36 | 17.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.62 ms | 0 | 1283.47 | 16.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1257.32 | 16.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1197.78 | 17.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1178.48 | 17.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.85 ms | 0 | 1123.85 | 18.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 90.93 us | 0 | 22803.60 | 909.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 55.97 us | 0 | 37051.73 | 559.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 140.15 us | 0 | 14795.37 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 143.69 us | 0 | 14431.17 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 304.99 us | 0 | 6798.96 | 3.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 226.90 us | 0 | 9138.87 | 2.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 245.96 us | 0 | 8430.54 | 2.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 287.50 us | 0 | 7212.45 | 2.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 948.21 us | 0 | 2186.87 | 9.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 928.51 us | 0 | 2233.26 | 9.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1857.88 | 11.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1944.85 | 10.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.04 ms | 0 | 1986.19 | 10.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.00 ms | 0 | 2068.40 | 10.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1778.34 | 11.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.21 ms | 0 | 1712.38 | 12.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.02 ms | 2 | 344.49 | 60.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.05 ms | 2 | 342.96 | 60.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 335.81 | 61.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.12 ms | 2 | 339.02 | 61.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.12 ms | 2 | 338.80 | 61.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 335.26 | 61.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.01 ms | 2 | 344.79 | 60.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.01 ms | 2 | 344.75 | 60.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 147.19 us | 0 | 14087.72 | 1.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 138.98 us | 0 | 14920.13 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.76 | 52.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.03 ms | 2 | 411.86 | 50.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.10 ms | 2 | 406.90 | 50.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.16 ms | 2 | 401.91 | 51.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.92 ms | 2 | 421.20 | 49.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 386.34 | 53.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 206.65 us | 0 | 10034.36 | 2.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 148.42 us | 0 | 13971.54 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 388.94 | 53.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.14 | 53.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.40 | 53.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.31 | 53.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.31 | 53.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.39 ms | 2 | 384.41 | 53.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 66.06 us | 0 | 31387.75 | 660.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.79 us | 0 | 39278.68 | 527.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 247.67 us | 0 | 8372.57 | 2.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 266.74 us | 0 | 7773.83 | 2.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 145.18 us | 0 | 14282.76 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 183.35 us | 0 | 11309.52 | 1.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 208.23 us | 0 | 9958.03 | 2.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 292.85 us | 0 | 7080.85 | 2.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.38 ms | 0 | 1497.55 | 13.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.38 ms | 0 | 1501.89 | 13.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1226.80 | 16.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.60 ms | 0 | 1294.21 | 16.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.77 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.55 ms | 0 | 1334.19 | 15.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1228.27 | 16.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1227.04 | 16.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 71.74 us | 0 | 28905.18 | 717.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 74.18 us | 0 | 27954.38 | 741.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 215.19 us | 0 | 9636.00 | 2.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 197.68 us | 0 | 10489.95 | 1.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 207.12 us | 0 | 10011.54 | 2.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 163.97 us | 0 | 12645.83 | 1.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 320.44 us | 0 | 6471.02 | 3.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 270.60 us | 0 | 7662.89 | 2.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 931.28 us | 0 | 2226.61 | 9.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 924.65 us | 0 | 2242.57 | 9.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2057.52 | 10.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1965.49 | 10.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2033.13 | 10.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1939.86 | 10.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1774.98 | 11.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1792.50 | 11.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.05 ms | 2 | 342.78 | 60.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.07 ms | 2 | 341.73 | 60.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 336.07 | 61.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.52 | 61.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.21 ms | 2 | 333.98 | 62.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.16 ms | 2 | 336.52 | 61.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.08 ms | 2 | 341.27 | 60.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.09 ms | 2 | 340.67 | 60.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 144.57 us | 0 | 14343.52 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 136.57 us | 0 | 15183.09 | 1.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.53 | 53.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.10 | 53.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.26 ms | 2 | 394.54 | 52.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.51 | 52.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.69 | 53.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.66 | 52.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 157.89 us | 0 | 13133.11 | 1.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 148.22 us | 0 | 13990.20 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.09 ms | 2 | 407.78 | 50.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.13 ms | 2 | 403.92 | 51.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.33 | 50.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.48 | 49.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 399.03 | 51.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.09 ms | 2 | 407.05 | 50.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 85.19 us | 0 | 24340.31 | 851.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 56.10 us | 0 | 36961.91 | 561.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 170.18 us | 0 | 12184.60 | 1.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 208.53 us | 0 | 9943.94 | 2.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 159.44 us | 0 | 13005.85 | 1.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 197.93 us | 0 | 10476.64 | 1.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 252.66 us | 0 | 8207.11 | 2.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 191.34 us | 0 | 10836.97 | 1.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1486.29 | 13.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1455.02 | 14.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.56 ms | 0 | 1329.90 | 15.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1223.15 | 16.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1243.48 | 16.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.58 ms | 0 | 1314.02 | 15.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.82 ms | 0 | 1136.94 | 18.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1068.72 | 19.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 77.43 us | 0 | 26779.97 | 774.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 54.95 us | 0 | 37738.87 | 549.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 219.39 us | 0 | 9451.70 | 2.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 191.47 us | 0 | 10829.67 | 1.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 155.89 us | 0 | 13301.77 | 1.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 255.70 us | 0 | 8109.44 | 2.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 418.31 us | 0 | 4957.04 | 4.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 620.12 us | 0 | 3343.85 | 6.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 927.15 us | 0 | 2236.52 | 9.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 921.15 us | 0 | 2251.10 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.04 ms | 0 | 1993.33 | 10.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 997.10 us | 0 | 2079.64 | 9.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1865.57 | 11.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.04 ms | 0 | 1996.32 | 10.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1768.81 | 11.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.19 ms | 0 | 1747.10 | 11.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.04 ms | 2 | 343.21 | 60.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.10 ms | 2 | 339.83 | 61.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 334.84 | 61.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.30 ms | 3 | 329.13 | 63.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.12 ms | 2 | 338.75 | 61.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.16 ms | 2 | 336.46 | 61.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.02 ms | 2 | 344.39 | 60.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.03 ms | 2 | 343.87 | 60.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 146.71 us | 0 | 14133.72 | 1.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 141.45 us | 0 | 14659.39 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.20 | 53.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.98 ms | 2 | 416.51 | 49.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.37 | 53.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.67 | 53.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.26 ms | 2 | 394.04 | 52.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.69 | 53.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 155.19 us | 0 | 13361.94 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 148.82 us | 0 | 13933.80 | 1.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.12 | 53.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.76 | 52.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.55 | 53.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.15 | 52.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.46 | 53.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.23 | 53.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 57.89 us | 0 | 35820.90 | 578.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.54 us | 0 | 39465.57 | 525.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 203.23 us | 0 | 10203.02 | 2.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 250.74 us | 0 | 8269.82 | 2.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 140.48 us | 0 | 14760.40 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 190.51 us | 0 | 10884.18 | 1.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 318.03 us | 0 | 6520.22 | 3.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 187.50 us | 0 | 11058.91 | 1.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.45 ms | 0 | 1432.82 | 14.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1452.50 | 14.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.58 ms | 0 | 1308.57 | 15.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.55 ms | 0 | 1338.63 | 15.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.61 ms | 0 | 1286.25 | 16.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.62 ms | 0 | 1281.33 | 16.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1107.35 | 18.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1205.27 | 17.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 55.89 us | 0 | 37102.11 | 558.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 68.70 us | 0 | 30184.72 | 686.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 235.42 us | 0 | 8808.24 | 2.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 156.36 us | 0 | 13261.45 | 1.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 196.75 us | 0 | 10539.00 | 1.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 164.68 us | 0 | 12591.62 | 1.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 261.55 us | 0 | 7928.24 | 2.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 235.09 us | 0 | 8820.64 | 2.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 921.06 us | 0 | 2251.32 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 919.21 us | 0 | 2255.85 | 9.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1858.38 | 11.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.04 ms | 0 | 1988.15 | 10.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1794.34 | 11.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2029.51 | 10.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.31 ms | 0 | 1586.44 | 13.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.27 ms | 0 | 1636.06 | 12.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.00 ms | 2 | 345.41 | 60.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.01 ms | 2 | 345.17 | 60.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.14 ms | 2 | 337.83 | 61.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 335.11 | 61.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.14 ms | 2 | 337.59 | 61.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 336.11 | 61.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.06 ms | 2 | 342.43 | 60.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.05 ms | 2 | 342.59 | 60.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 139.09 us | 0 | 14908.76 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 145.44 us | 0 | 14257.43 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.06 | 48.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.80 | 52.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 393.04 | 52.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.78 | 52.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.83 | 52.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.10 ms | 2 | 406.35 | 51.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 163.27 us | 0 | 12700.12 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 150.92 us | 0 | 13740.09 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.56 | 49.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.25 ms | 2 | 394.97 | 52.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.41 | 48.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.39 | 53.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.64 | 48.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.82 | 52.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 58.67 us | 0 | 35344.65 | 586.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 47.06 us | 0 | 44065.71 | 470.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 143.88 us | 0 | 14412.01 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 194.45 us | 0 | 10664.14 | 1.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 169.40 us | 0 | 12240.56 | 1.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 128.55 us | 0 | 16130.81 | 1.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 190.08 us | 0 | 10909.32 | 1.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 191.70 us | 0 | 10817.07 | 1.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.41 ms | 0 | 1469.88 | 14.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1443.49 | 14.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.55 ms | 0 | 1338.48 | 15.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1258.63 | 16.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1270.92 | 16.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1262.69 | 16.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1190.31 | 17.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.83 ms | 0 | 1133.01 | 18.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 116.94 us | 0 | 17731.41 | 1.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.62 us | 0 | 39410.07 | 526.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 154.19 us | 0 | 13448.17 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 279.17 us | 0 | 7427.73 | 2.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 235.35 us | 0 | 8810.56 | 2.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 148.19 us | 0 | 13992.47 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 234.48 us | 0 | 8843.55 | 2.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 256.17 us | 0 | 8094.66 | 2.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 922.14 us | 0 | 2248.68 | 9.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 965.93 us | 0 | 2146.75 | 9.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2027.86 | 10.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1941.44 | 10.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1865.09 | 11.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2040.81 | 10.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1939.08 | 10.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1977.19 | 10.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.02 ms | 2 | 344.20 | 60.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.04 ms | 2 | 343.35 | 60.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.65 | 61.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.27 ms | 3 | 330.51 | 62.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.21 ms | 2 | 334.12 | 62.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.14 ms | 2 | 337.74 | 61.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.06 ms | 2 | 342.06 | 60.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.09 ms | 2 | 340.46 | 60.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 139.91 us | 0 | 14821.49 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 137.23 us | 0 | 15109.96 | 1.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.04 | 48.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.67 | 53.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.35 | 53.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.94 | 53.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.07 ms | 2 | 408.63 | 50.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.40 | 53.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 159.20 us | 0 | 13025.21 | 1.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 147.98 us | 0 | 14012.89 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.16 ms | 2 | 401.93 | 51.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.15 ms | 2 | 402.62 | 51.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.17 ms | 2 | 401.21 | 51.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.89 | 53.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.93 | 53.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.47 ms | 2 | 379.20 | 54.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 90.04 us | 0 | 23029.76 | 900.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 60.05 us | 0 | 34533.52 | 600.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 212.08 us | 0 | 9777.53 | 2.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 199.17 us | 0 | 10411.00 | 1.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 142.16 us | 0 | 14586.18 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 130.75 us | 0 | 15859.27 | 1.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 225.69 us | 0 | 9188.03 | 2.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 271.75 us | 0 | 7630.66 | 2.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.41 ms | 0 | 1472.17 | 14.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1437.49 | 14.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.53 ms | 0 | 1357.21 | 15.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1208.92 | 17.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.54 ms | 0 | 1344.09 | 15.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1273.63 | 16.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.83 ms | 0 | 1131.92 | 18.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1222.11 | 16.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 73.98 us | 0 | 28028.44 | 739.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 56.12 us | 0 | 36949.39 | 561.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 167.56 us | 0 | 12375.49 | 1.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 131.69 us | 0 | 15745.71 | 1.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 152.08 us | 0 | 13634.66 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 165.90 us | 0 | 12499.40 | 1.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 338.19 us | 0 | 6131.41 | 3.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 239.72 us | 0 | 8650.02 | 2.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 921.50 us | 0 | 2250.23 | 9.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 927.43 us | 0 | 2235.85 | 9.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.03 ms | 0 | 2008.78 | 10.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.00 ms | 0 | 2066.81 | 10.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1933.82 | 10.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.03 ms | 0 | 2012.01 | 10.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1870.15 | 11.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.18 ms | 0 | 1758.50 | 11.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
