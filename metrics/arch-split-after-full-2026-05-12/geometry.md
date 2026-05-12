# Eidos geometry Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.05 ms | 2 | 342.89 | 60.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.06 ms | 2 | 342.18 | 60.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.21 | 62.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.46 ms | 3 | 321.00 | 64.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.33 ms | 3 | 327.84 | 63.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.29 ms | 3 | 329.64 | 62.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.01 ms | 2 | 344.96 | 60.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.08 ms | 2 | 341.27 | 60.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 151.75 us | 0 | 13664.85 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 144.62 us | 0 | 14338.07 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.91 | 52.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.26 | 53.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.18 | 53.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.74 | 53.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.72 | 48.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.04 ms | 2 | 343.41 | 60.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 165.69 us | 0 | 12514.64 | 1.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 151.10 us | 0 | 13723.09 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 451.85 | 45.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.63 ms | 2 | 447.42 | 46.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.27 | 48.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.21 | 48.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 467.32 | 44.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.55 ms | 2 | 455.29 | 45.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 60.05 us | 0 | 34534.10 | 600.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 65.77 us | 0 | 31526.13 | 657.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 156.75 us | 0 | 13228.79 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 139.03 us | 0 | 14914.77 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 203.35 us | 0 | 10196.95 | 2.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 182.94 us | 0 | 11334.62 | 1.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 197.93 us | 0 | 10476.27 | 1.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 252.83 us | 0 | 8201.66 | 2.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.46 ms | 0 | 1422.31 | 14.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1476.00 | 14.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1155.02 | 17.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1267.52 | 16.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1208.49 | 17.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1318.10 | 15.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1108.11 | 18.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1256.62 | 16.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 75.17 us | 0 | 27586.94 | 751.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 57.27 us | 0 | 36204.91 | 572.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 200.23 us | 0 | 10356.04 | 2.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 154.15 us | 0 | 13451.83 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 152.02 us | 0 | 13640.58 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 144.94 us | 0 | 14306.61 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 185.09 us | 0 | 11203.26 | 1.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 205.85 us | 0 | 10073.11 | 2.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 517.93 us | 0 | 4003.60 | 5.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 490.74 us | 0 | 4225.46 | 4.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 662.22 us | 0 | 3131.30 | 6.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 630.06 us | 0 | 3291.14 | 6.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 626.12 us | 0 | 3311.83 | 6.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 661.02 us | 0 | 3136.95 | 6.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 726.41 us | 0 | 2854.59 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 732.05 us | 0 | 2832.57 | 7.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.26 ms | 3 | 331.29 | 62.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.21 ms | 2 | 334.01 | 62.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.21 ms | 2 | 333.89 | 62.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.62 ms | 3 | 313.29 | 66.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 7.18 ms | 3 | 288.97 | 71.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 7.30 ms | 3 | 284.05 | 73.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.08 ms | 2 | 341.09 | 60.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.21 ms | 2 | 333.75 | 62.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 140.48 us | 0 | 14760.61 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 139.40 us | 0 | 14875.50 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.59 | 53.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.40 | 48.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.23 ms | 2 | 396.46 | 52.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.45 | 53.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.27 | 53.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.80 | 52.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 173.30 us | 0 | 11965.45 | 1.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 146.80 us | 0 | 14125.63 | 1.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 421.94 | 49.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.23 | 49.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.63 ms | 2 | 448.04 | 46.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.67 ms | 2 | 444.24 | 46.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.87 | 44.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 415.03 | 49.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 66.17 us | 0 | 31339.83 | 661.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.79 us | 0 | 39280.17 | 527.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 246.42 us | 0 | 8414.76 | 2.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 161.80 us | 0 | 12816.14 | 1.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 154.53 us | 0 | 13418.49 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 156.63 us | 0 | 13238.93 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 386.05 us | 0 | 5371.39 | 3.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 225.59 us | 0 | 9191.73 | 2.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.41 ms | 0 | 1467.09 | 14.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1437.00 | 14.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1053.68 | 19.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.78 ms | 0 | 1162.98 | 17.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1175.65 | 17.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1100.25 | 18.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.82 ms | 0 | 1138.38 | 18.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.78 ms | 0 | 1163.32 | 17.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 68.12 us | 0 | 30440.85 | 681.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 53.05 us | 0 | 39089.13 | 530.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 160.40 us | 0 | 12927.84 | 1.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 179.93 us | 0 | 11524.74 | 1.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 221.92 us | 0 | 9344.03 | 2.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 176.44 us | 0 | 11752.17 | 1.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 316.69 us | 0 | 6547.83 | 3.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 314.89 us | 0 | 6585.09 | 3.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 495.48 us | 0 | 4185.00 | 4.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 499.40 us | 0 | 4152.19 | 4.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 599.77 us | 0 | 3457.32 | 6.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 579.34 us | 0 | 3579.23 | 5.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 670.73 us | 0 | 3091.58 | 6.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 583.12 us | 0 | 3556.03 | 5.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 718.90 us | 0 | 2884.41 | 7.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 760.34 us | 0 | 2727.19 | 7.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.06 ms | 2 | 342.32 | 60.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.07 ms | 2 | 341.72 | 60.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.29 | 61.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.28 | 61.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.21 ms | 2 | 333.83 | 62.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.28 ms | 3 | 330.24 | 62.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.13 ms | 2 | 338.25 | 61.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.07 ms | 2 | 341.55 | 60.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 140.84 us | 0 | 14722.99 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 139.57 us | 0 | 14856.85 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.95 | 52.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.60 | 52.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.78 | 52.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.56 | 53.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.86 | 53.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.40 | 53.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 158.16 us | 0 | 13110.61 | 1.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 146.27 us | 0 | 14176.43 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.14 | 49.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 427.02 | 48.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.91 | 48.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.70 | 44.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 424.77 | 48.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 470.01 | 44.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54.79 us | 0 | 37846.32 | 547.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 56.79 us | 0 | 36512.18 | 567.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 201.60 us | 0 | 10285.82 | 2.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 152.21 us | 0 | 13623.73 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 202.80 us | 0 | 10224.90 | 2.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 158.09 us | 0 | 13116.58 | 1.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 252.23 us | 0 | 8221.04 | 2.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 225.16 us | 0 | 9209.41 | 2.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1484.81 | 13.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1440.83 | 14.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.61 ms | 0 | 1286.91 | 16.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.83 ms | 0 | 1134.42 | 18.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.60 ms | 0 | 1299.85 | 15.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1213.16 | 17.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1190.63 | 17.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.79 ms | 0 | 1155.44 | 17.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 52.99 us | 0 | 39131.17 | 529.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.44 us | 0 | 39542.33 | 524.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 188.80 us | 0 | 10983.23 | 1.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 241.66 us | 0 | 8580.51 | 2.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 168.00 us | 0 | 12343.08 | 1.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 195.09 us | 0 | 10628.89 | 1.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 229.04 us | 0 | 9053.36 | 2.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 262.29 us | 0 | 7905.81 | 2.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 515.37 us | 0 | 4023.56 | 5.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 497.82 us | 0 | 4165.33 | 4.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 578.25 us | 0 | 3586.02 | 5.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 599.74 us | 0 | 3457.49 | 6.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 671.37 us | 0 | 3088.61 | 6.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 574.05 us | 0 | 3612.21 | 5.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 760.21 us | 0 | 2727.66 | 7.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 884.58 us | 0 | 2344.17 | 8.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.09 ms | 2 | 340.27 | 60.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.10 ms | 2 | 339.78 | 61.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 335.19 | 61.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.23 ms | 3 | 332.92 | 62.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.28 | 62.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.69 | 61.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.11 ms | 2 | 339.37 | 61.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.13 ms | 2 | 338.51 | 61.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 140.67 us | 0 | 14741.30 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 140.99 us | 0 | 14707.74 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.44 | 48.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 387.95 | 53.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.29 | 48.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 390.90 | 53.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 390.02 | 53.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.26 ms | 2 | 393.86 | 52.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 202.22 us | 0 | 10254.08 | 2.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 150.18 us | 0 | 13807.52 | 1.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.97 ms | 2 | 417.41 | 49.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.70 | 49.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.51 | 49.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 422.96 | 49.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.43 | 48.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.41 | 49.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 55.85 us | 0 | 37128.69 | 558.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.97 us | 0 | 39144.47 | 529.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 175.78 us | 0 | 11796.30 | 1.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 138.24 us | 0 | 14999.78 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 217.02 us | 0 | 9555.06 | 2.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 164.93 us | 0 | 12572.30 | 1.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 290.89 us | 0 | 7128.49 | 2.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 204.01 us | 0 | 10164.01 | 2.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.45 ms | 0 | 1425.37 | 14.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.41 ms | 0 | 1466.99 | 14.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1236.53 | 16.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1204.78 | 17.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1188.59 | 17.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1181.98 | 17.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1041.76 | 19.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.87 ms | 0 | 1111.14 | 18.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 65.20 us | 0 | 31801.73 | 652.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 61.24 us | 0 | 33858.56 | 612.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 222.11 us | 0 | 9336.00 | 2.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 140.93 us | 0 | 14714.21 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 166.28 us | 0 | 12470.38 | 1.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 131.87 us | 0 | 15724.22 | 1.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 260.07 us | 0 | 7973.15 | 2.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 268.47 us | 0 | 7723.74 | 2.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 492.67 us | 0 | 4208.89 | 4.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 491.58 us | 0 | 4218.20 | 4.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 658.85 us | 0 | 3147.28 | 6.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 663.66 us | 0 | 3124.50 | 6.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 596.31 us | 0 | 3477.36 | 5.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 600.94 us | 0 | 3450.58 | 6.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 698.64 us | 0 | 2968.05 | 6.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 751.45 us | 0 | 2759.47 | 7.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.08 ms | 2 | 341.16 | 60.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.32 ms | 3 | 328.20 | 63.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.54 ms | 3 | 316.93 | 65.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.16 ms | 2 | 336.85 | 61.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.61 | 61.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.34 | 61.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.15 ms | 2 | 337.01 | 61.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.71 ms | 3 | 308.85 | 67.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 140.49 us | 0 | 14760.08 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 139.81 us | 0 | 14831.13 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.01 | 52.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.08 | 52.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.67 | 52.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.85 | 53.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.54 | 52.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.34 | 52.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 149.69 us | 0 | 13853.09 | 1.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 147.94 us | 0 | 14016.30 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.99 ms | 2 | 415.63 | 49.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.55 | 49.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.47 | 48.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 423.82 | 48.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.82 | 49.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.77 ms | 2 | 435.03 | 47.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 62.47 us | 0 | 33191.94 | 624.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.89 us | 0 | 39202.93 | 528.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 181.80 us | 0 | 11406.19 | 1.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 155.67 us | 0 | 13320.31 | 1.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 168.85 us | 0 | 12280.80 | 1.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 132.26 us | 0 | 15678.33 | 1.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 244.78 us | 0 | 8471.35 | 2.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 274.84 us | 0 | 7544.67 | 2.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1482.81 | 13.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.39 ms | 0 | 1496.46 | 13.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1173.74 | 17.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.60 ms | 0 | 1298.33 | 15.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1218.93 | 17.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.60 ms | 0 | 1298.75 | 15.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1170.80 | 17.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1238.99 | 16.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 61.95 us | 0 | 33471.61 | 619.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 59.72 us | 0 | 34721.45 | 597.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 269.94 us | 0 | 7681.85 | 2.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 133.50 us | 0 | 15532.24 | 1.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 181.59 us | 0 | 11418.88 | 1.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 268.06 us | 0 | 7735.58 | 2.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 185.69 us | 0 | 11166.82 | 1.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 201.33 us | 0 | 10299.30 | 2.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 508.31 us | 0 | 4079.44 | 5.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 489.34 us | 0 | 4237.54 | 4.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 638.76 us | 0 | 3246.30 | 6.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 670.11 us | 0 | 3094.44 | 6.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 593.00 us | 0 | 3496.82 | 5.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 566.46 us | 0 | 3660.63 | 5.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 699.23 us | 0 | 2965.54 | 6.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 655.01 us | 0 | 3165.76 | 6.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.30 | 62.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.11 ms | 2 | 339.25 | 61.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.22 ms | 2 | 333.62 | 62.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 7.12 ms | 3 | 291.08 | 71.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 7.57 ms | 3 | 273.79 | 75.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 7.55 ms | 3 | 274.50 | 75.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 7.40 ms | 3 | 280.37 | 73.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 7.43 ms | 3 | 279.21 | 74.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 166.50 us | 0 | 12454.05 | 1.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 153.37 us | 0 | 13520.25 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.02 | 54.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.49 | 48.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.11 | 53.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.36 | 48.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.21 | 48.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 425.34 | 48.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 166.31 us | 0 | 12468.36 | 1.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 174.34 us | 0 | 11893.86 | 1.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.67 | 45.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 423.94 | 48.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 418.76 | 49.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 464.11 | 44.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 425.81 | 48.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.77 | 48.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 63.73 us | 0 | 32537.27 | 637.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 63.47 us | 0 | 32673.13 | 634.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 230.66 us | 0 | 8989.97 | 2.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 187.16 us | 0 | 11079.53 | 1.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 151.49 us | 0 | 13688.21 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 230.07 us | 0 | 9012.79 | 2.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 220.78 us | 0 | 9391.98 | 2.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 251.86 us | 0 | 8233.28 | 2.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1440.28 | 14.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.47 ms | 0 | 1410.67 | 14.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1323.96 | 15.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.62 ms | 0 | 1283.54 | 16.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.59 ms | 0 | 1305.74 | 15.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.62 ms | 0 | 1280.00 | 16.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1155.19 | 17.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.85 ms | 0 | 1118.19 | 18.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 140.22 us | 0 | 14787.98 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 54.37 us | 0 | 38138.68 | 543.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 151.25 us | 0 | 13709.30 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 173.28 us | 0 | 11966.97 | 1.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 222.28 us | 0 | 9328.69 | 2.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 176.75 us | 0 | 11732.16 | 1.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 170.31 us | 0 | 12175.37 | 1.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 231.17 us | 0 | 8970.06 | 2.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 524.67 us | 0 | 3952.21 | 5.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 494.07 us | 0 | 4196.97 | 4.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 612.31 us | 0 | 3386.51 | 6.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 675.74 us | 0 | 3068.65 | 6.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 694.14 us | 0 | 2987.28 | 6.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 569.94 us | 0 | 3638.25 | 5.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 764.56 us | 0 | 2712.16 | 7.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 727.41 us | 0 | 2850.66 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.47 | 62.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.11 ms | 2 | 339.57 | 61.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.12 ms | 2 | 338.81 | 61.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.53 | 62.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.15 ms | 2 | 337.20 | 61.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.12 ms | 2 | 339.08 | 61.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.52 | 61.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.13 ms | 2 | 338.04 | 61.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 139.93 us | 0 | 14818.63 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 138.99 us | 0 | 14918.63 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.59 | 48.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.01 ms | 2 | 413.96 | 50.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.62 | 48.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.83 | 48.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.50 | 48.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.47 | 48.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 154.85 us | 0 | 13390.94 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 146.71 us | 0 | 14134.39 | 1.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 424.58 | 48.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.42 ms | 2 | 468.91 | 44.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 465.28 | 44.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 418.65 | 49.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.38 | 49.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.75 ms | 2 | 436.83 | 47.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 66.13 us | 0 | 31355.00 | 661.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 55.60 us | 0 | 37292.95 | 556.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 139.32 us | 0 | 14883.83 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 193.89 us | 0 | 10694.89 | 1.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 161.66 us | 0 | 12827.00 | 1.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 174.09 us | 0 | 11911.08 | 1.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 225.80 us | 0 | 9183.35 | 2.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 259.89 us | 0 | 7978.85 | 2.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1441.41 | 14.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.39 ms | 0 | 1496.17 | 13.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1270.11 | 16.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1242.43 | 16.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1260.06 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.59 ms | 0 | 1305.68 | 15.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.79 ms | 0 | 1159.60 | 17.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1209.64 | 17.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 71.23 us | 0 | 29110.51 | 712.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 61.73 us | 0 | 33591.99 | 617.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 162.44 us | 0 | 12765.64 | 1.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 184.04 us | 0 | 11267.30 | 1.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 163.58 us | 0 | 12676.44 | 1.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 128.88 us | 0 | 16089.76 | 1.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 266.90 us | 0 | 7769.32 | 2.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 367.13 us | 0 | 5648.20 | 3.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 500.25 us | 0 | 4145.14 | 5.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 499.84 us | 0 | 4148.51 | 5.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 580.11 us | 0 | 3574.52 | 5.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 606.17 us | 0 | 3420.80 | 6.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 572.06 us | 0 | 3624.77 | 5.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 602.15 us | 0 | 3443.65 | 6.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 681.96 us | 0 | 3040.63 | 6.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 676.42 us | 0 | 3065.53 | 6.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
