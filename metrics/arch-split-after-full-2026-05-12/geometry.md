# Eidos geometry Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.15 ms | 2 | 336.92 | 61.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.59 | 61.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.25 ms | 3 | 331.90 | 62.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 335.84 | 61.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.21 ms | 2 | 333.94 | 62.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.34 ms | 3 | 327.06 | 63.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.16 ms | 2 | 336.78 | 61.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 335.14 | 61.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 140.28 us | 0 | 14781.44 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 137.34 us | 0 | 15098.41 | 1.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.49 | 50.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.20 | 53.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.90 | 52.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.07 ms | 2 | 408.89 | 50.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 429.79 | 48.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.67 | 52.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 163.01 us | 0 | 12720.30 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 153.09 us | 0 | 13545.33 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.24 | 50.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.42 ms | 2 | 382.59 | 54.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.78 | 53.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 385.79 | 53.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.42 ms | 2 | 382.67 | 54.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.50 | 53.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 93.76 us | 0 | 22116.04 | 937.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 59.58 us | 0 | 34804.21 | 595.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 154.90 us | 0 | 13386.79 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 132.24 us | 0 | 15680.23 | 1.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 201.73 us | 0 | 10279.24 | 2.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 161.29 us | 0 | 12856.27 | 1.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 177.41 us | 0 | 11687.92 | 1.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 273.35 us | 0 | 7585.85 | 2.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.46 ms | 0 | 1418.77 | 14.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1438.62 | 14.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.54 ms | 0 | 1344.05 | 15.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1242.32 | 16.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1248.99 | 16.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.57 ms | 0 | 1320.47 | 15.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1151.11 | 18.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1236.85 | 16.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 68.90 us | 0 | 30097.54 | 688.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 56.64 us | 0 | 36610.17 | 566.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 269.97 us | 0 | 7680.82 | 2.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 193.34 us | 0 | 10724.98 | 1.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 162.94 us | 0 | 12726.00 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 203.39 us | 0 | 10195.09 | 2.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 299.21 us | 0 | 6930.30 | 2.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 203.74 us | 0 | 10177.48 | 2.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 930.52 us | 0 | 2228.43 | 9.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 923.01 us | 0 | 2246.56 | 9.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1769.32 | 11.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1840.41 | 11.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.08 ms | 0 | 1928.82 | 10.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1804.18 | 11.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1865.19 | 11.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1805.18 | 11.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.14 ms | 2 | 337.77 | 61.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.15 ms | 2 | 336.93 | 61.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.46 | 63.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.34 ms | 3 | 327.13 | 63.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.26 ms | 3 | 331.29 | 62.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.34 ms | 3 | 327.04 | 63.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.34 | 62.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.34 | 62.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 143.80 us | 0 | 14420.43 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 141.11 us | 0 | 14694.71 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 387.96 | 53.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.03 | 54.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.45 | 52.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.46 ms | 2 | 379.54 | 54.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.46 ms | 2 | 379.69 | 54.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.25 | 53.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 219.28 us | 0 | 9456.62 | 2.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 150.94 us | 0 | 13737.82 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.42 ms | 2 | 382.64 | 54.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.39 ms | 2 | 385.03 | 53.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 388.80 | 53.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.33 | 53.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.29 | 52.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.23 ms | 2 | 396.41 | 52.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 57.72 us | 0 | 35926.40 | 577.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 53.83 us | 0 | 38519.84 | 538.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 189.17 us | 0 | 10961.80 | 1.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 145.64 us | 0 | 14237.85 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 218.13 us | 0 | 9506.08 | 2.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 187.05 us | 0 | 11085.63 | 1.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 263.35 us | 0 | 7874.05 | 2.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 228.41 us | 0 | 9078.37 | 2.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.39 ms | 0 | 1488.37 | 13.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1457.75 | 14.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.60 ms | 0 | 1298.69 | 15.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1222.67 | 16.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.61 ms | 0 | 1290.82 | 16.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.61 ms | 0 | 1286.28 | 16.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1168.54 | 17.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1151.36 | 18.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 53.50 us | 0 | 38757.43 | 535.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 51.45 us | 0 | 40302.42 | 514.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 142.76 us | 0 | 14525.38 | 1.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 191.99 us | 0 | 10800.84 | 1.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 186.52 us | 0 | 11117.43 | 1.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 219.94 us | 0 | 9428.15 | 2.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 259.61 us | 0 | 7987.43 | 2.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 285.35 us | 0 | 7266.76 | 2.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 930.41 us | 0 | 2228.69 | 9.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 929.00 us | 0 | 2232.09 | 9.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.01 ms | 0 | 2043.45 | 10.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1979.25 | 10.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 999.52 us | 0 | 2074.59 | 10.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.09 ms | 0 | 1895.98 | 10.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1831.17 | 11.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1774.72 | 11.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.23 ms | 3 | 332.79 | 62.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.66 | 61.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.48 | 63.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.36 ms | 3 | 325.81 | 63.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.44 ms | 3 | 321.95 | 64.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.31 ms | 3 | 328.39 | 63.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.25 ms | 3 | 331.54 | 62.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.22 ms | 3 | 333.32 | 62.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 137.38 us | 0 | 15093.46 | 1.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 137.67 us | 0 | 15061.89 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.51 | 51.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.54 | 49.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 393.10 | 52.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.83 | 53.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.20 | 53.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 419.32 | 49.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 174.59 us | 0 | 11876.97 | 1.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 153.05 us | 0 | 13548.60 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 386.45 | 53.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.03 | 52.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.39 ms | 2 | 384.80 | 53.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 387.08 | 53.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.47 ms | 2 | 379.24 | 54.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.46 ms | 2 | 379.48 | 54.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 65.00 us | 0 | 31902.52 | 649.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 54.83 us | 0 | 37816.64 | 548.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 223.77 us | 0 | 9266.82 | 2.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 139.10 us | 0 | 14907.58 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 195.36 us | 0 | 10614.25 | 1.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 144.17 us | 0 | 14383.02 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 200.89 us | 0 | 10322.07 | 2.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 256.27 us | 0 | 8091.59 | 2.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1439.04 | 14.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.39 ms | 0 | 1491.95 | 13.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.61 ms | 0 | 1289.95 | 16.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1176.17 | 17.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.62 ms | 0 | 1280.26 | 16.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1222.63 | 16.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1248.34 | 16.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1070.85 | 19.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 67.94 us | 0 | 30523.29 | 679.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.95 us | 0 | 39161.47 | 529.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 159.23 us | 0 | 13022.92 | 1.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 141.77 us | 0 | 14626.51 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 271.16 us | 0 | 7647.17 | 2.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 138.71 us | 0 | 14949.71 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 278.61 us | 0 | 7442.61 | 2.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 234.76 us | 0 | 8832.81 | 2.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 931.29 us | 0 | 2226.59 | 9.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 924.80 us | 0 | 2242.22 | 9.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1971.02 | 10.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.08 ms | 0 | 1927.30 | 10.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.05 ms | 0 | 1968.44 | 10.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1939.95 | 10.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1765.71 | 11.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.31 ms | 0 | 1586.29 | 13.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 336.13 | 61.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 334.82 | 61.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.43 ms | 3 | 322.68 | 64.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.35 ms | 3 | 326.36 | 63.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.33 ms | 3 | 327.49 | 63.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.30 ms | 3 | 329.18 | 62.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.65 | 61.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.51 | 62.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 139.15 us | 0 | 14902.23 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 139.93 us | 0 | 14818.73 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.70 | 52.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.21 | 53.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.10 ms | 2 | 406.79 | 50.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.71 | 52.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.63 | 53.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.01 | 48.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 156.91 us | 0 | 13215.56 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 154.94 us | 0 | 13383.42 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 390.92 | 53.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.69 | 52.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.56 | 48.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 390.08 | 53.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 383.91 | 54.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.20 | 48.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 63.84 us | 0 | 32479.68 | 638.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 54.74 us | 0 | 37877.43 | 547.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 158.81 us | 0 | 13056.70 | 1.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 208.14 us | 0 | 9962.72 | 2.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 181.91 us | 0 | 11399.17 | 1.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 136.56 us | 0 | 15184.31 | 1.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 252.26 us | 0 | 8220.16 | 2.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 216.03 us | 0 | 9598.80 | 2.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1476.63 | 14.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1452.17 | 14.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.58 ms | 0 | 1312.87 | 15.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1186.86 | 17.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.78 ms | 0 | 1167.81 | 17.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1208.14 | 17.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1244.73 | 16.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.88 ms | 0 | 1105.08 | 18.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 87.12 us | 0 | 23800.56 | 871.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 59.32 us | 0 | 34956.76 | 593.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 209.41 us | 0 | 9902.34 | 2.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 220.91 us | 0 | 9386.54 | 2.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 216.58 us | 0 | 9574.11 | 2.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 217.75 us | 0 | 9522.63 | 2.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 270.82 us | 0 | 7656.63 | 2.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 277.58 us | 0 | 7470.20 | 2.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 921.73 us | 0 | 2249.68 | 9.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 921.73 us | 0 | 2249.69 | 9.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.04 ms | 0 | 1994.70 | 10.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2025.98 | 10.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1798.26 | 11.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.00 ms | 0 | 2065.76 | 10.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.25 ms | 0 | 1656.44 | 12.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1806.66 | 11.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 335.15 | 61.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.25 ms | 3 | 331.98 | 62.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.35 ms | 3 | 326.71 | 63.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.26 ms | 3 | 331.17 | 62.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.36 ms | 3 | 326.22 | 63.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.42 ms | 3 | 322.99 | 64.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.24 ms | 3 | 332.07 | 62.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.13 ms | 2 | 338.28 | 61.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 149.20 us | 0 | 13898.40 | 1.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 141.35 us | 0 | 14669.45 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.68 | 53.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.67 | 53.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.77 | 53.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.67 | 53.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 390.01 | 53.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.17 ms | 2 | 401.20 | 51.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 155.00 us | 0 | 13378.06 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 154.69 us | 0 | 13404.79 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 386.20 | 53.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.22 ms | 2 | 397.16 | 52.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.11 ms | 2 | 406.05 | 51.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.70 | 53.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.76 | 53.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.39 ms | 2 | 384.51 | 53.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 70.76 us | 0 | 29305.93 | 707.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 57.75 us | 0 | 35905.25 | 577.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 147.89 us | 0 | 14021.61 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 145.94 us | 0 | 14208.77 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 209.06 us | 0 | 9918.78 | 2.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 234.01 us | 0 | 8861.16 | 2.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 232.20 us | 0 | 8930.27 | 2.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 241.87 us | 0 | 8573.38 | 2.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.45 ms | 0 | 1433.63 | 14.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.41 ms | 0 | 1468.34 | 14.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.56 ms | 0 | 1328.84 | 15.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1249.56 | 16.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1267.29 | 16.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.60 ms | 0 | 1293.60 | 16.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1029.51 | 20.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1228.23 | 16.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 62.70 us | 0 | 33069.66 | 627.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 57.93 us | 0 | 35794.92 | 579.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 277.31 us | 0 | 7477.42 | 2.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 170.34 us | 0 | 12173.66 | 1.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 143.11 us | 0 | 14489.25 | 1.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 140.97 us | 0 | 14709.10 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 319.41 us | 0 | 6491.95 | 3.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 221.21 us | 0 | 9373.86 | 2.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 938.00 us | 0 | 2210.67 | 9.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 923.09 us | 0 | 2246.38 | 9.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1840.86 | 11.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.08 ms | 0 | 1928.86 | 10.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1954.55 | 10.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.03 ms | 0 | 2007.58 | 10.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1787.58 | 11.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1734.26 | 11.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.20 ms | 2 | 334.24 | 62.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.25 ms | 3 | 331.58 | 62.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.33 ms | 3 | 327.38 | 63.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 6.16 ms | 2 | 336.41 | 61.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.39 ms | 3 | 324.57 | 63.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.32 ms | 3 | 328.23 | 63.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.25 ms | 3 | 331.55 | 62.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.34 ms | 3 | 326.93 | 63.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 137.74 us | 0 | 15054.67 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 137.09 us | 0 | 15126.27 | 1.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.98 ms | 2 | 416.28 | 49.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 425.60 | 48.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.01 ms | 2 | 413.57 | 50.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.98 ms | 2 | 416.53 | 49.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 425.33 | 48.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.55 | 50.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 197.61 us | 0 | 10493.61 | 1.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 157.72 us | 0 | 13147.02 | 1.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.35 | 48.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.89 | 52.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.97 ms | 2 | 416.96 | 49.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.43 | 48.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.10 ms | 2 | 406.87 | 50.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.03 ms | 2 | 412.15 | 50.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 58.02 us | 0 | 35742.48 | 580.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 78.37 us | 0 | 26460.45 | 783.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 150.23 us | 0 | 13802.56 | 1.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 134.26 us | 0 | 15444.77 | 1.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 199.53 us | 0 | 10392.27 | 2.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 178.42 us | 0 | 11621.95 | 1.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 249.49 us | 0 | 8311.46 | 2.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 223.31 us | 0 | 9285.95 | 2.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.58 ms | 0 | 1308.60 | 15.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.53 ms | 0 | 1356.40 | 15.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.60 ms | 0 | 1299.69 | 15.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.62 ms | 0 | 1279.17 | 16.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1203.48 | 17.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.58 ms | 0 | 1310.87 | 15.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.84 ms | 0 | 1126.64 | 18.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.90 ms | 0 | 1089.66 | 19.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54.83 us | 0 | 37820.78 | 548.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 52.62 us | 0 | 39410.07 | 526.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 141.85 us | 0 | 14618.67 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 183.26 us | 0 | 11315.13 | 1.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 251.84 us | 0 | 8233.67 | 2.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 213.15 us | 0 | 9728.31 | 2.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 236.84 us | 0 | 8755.39 | 2.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 270.16 us | 0 | 7675.37 | 2.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 963.70 us | 0 | 2151.70 | 9.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 933.22 us | 0 | 2221.98 | 9.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2034.79 | 10.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.03 ms | 0 | 2019.89 | 10.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1951.23 | 10.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.04 ms | 0 | 1987.92 | 10.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1873.06 | 11.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.51 ms | 0 | 1377.27 | 15.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.18 ms | 2 | 335.39 | 61.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.17 ms | 2 | 335.95 | 61.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RG24 | RG24 | Native | Native | 1920x1080 | 10 | 6.26 ms | 3 | 331.46 | 62.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 10 | 7.21 ms | 3 | 287.56 | 72.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 10 | 6.40 ms | 3 | 323.88 | 64.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BG24 | BG24 | Native | Native | 1920x1080 | 10 | 6.26 ms | 3 | 331.11 | 62.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | RGBA | RGBA | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 334.79 | 61.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | resize_nearest | nearest-neighbor downscale resampling | BGRA | BGRA | Native | Native | 1920x1080 | 10 | 6.19 ms | 2 | 335.06 | 61.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 146.19 us | 0 | 14184.18 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 143.68 us | 0 | 14432.27 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 388.80 | 53.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.24 | 52.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.40 | 52.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 383.69 | 54.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.41 ms | 2 | 383.60 | 54.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rotate | 180-degree frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.97 ms | 2 | 416.81 | 49.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 161.50 us | 0 | 12839.79 | 1.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 153.31 us | 0 | 13525.54 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 383.69 | 54.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 390.03 | 53.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.64 | 53.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.07 ms | 2 | 408.93 | 50.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 424.79 | 48.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flip | horizontal frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.91 | 49.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 10 | 64.32 us | 0 | 32238.81 | 643.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 10 | 59.13 us | 0 | 35069.68 | 591.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 144.81 us | 0 | 14318.96 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 122.67 us | 0 | 16904.58 | 1.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 123.59 us | 0 | 16778.06 | 1.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 161.55 us | 0 | 12835.42 | 1.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 229.50 us | 0 | 9035.25 | 2.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | crop | identity rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 238.44 us | 0 | 8696.64 | 2.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.41 ms | 0 | 1474.33 | 14.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1451.49 | 14.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.54 ms | 0 | 1346.05 | 15.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.58 ms | 0 | 1314.13 | 15.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1227.96 | 16.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1255.17 | 16.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1175.67 | 17.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1153.92 | 17.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 82.25 us | 0 | 25211.86 | 822.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 54.49 us | 0 | 38055.39 | 544.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 131.66 us | 0 | 15749.06 | 1.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 191.92 us | 0 | 10804.73 | 1.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 153.71 us | 0 | 13489.99 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 146.43 us | 0 | 14161.42 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 241.28 us | 0 | 8593.99 | 2.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_identity_copy | identity affine nearest warp copy fast path, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 245.63 us | 0 | 8441.90 | 2.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 10 | 927.25 us | 0 | 2236.29 | 9.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 10 | 949.92 us | 0 | 2182.93 | 9.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.09 ms | 0 | 1908.91 | 10.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2042.73 | 10.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1949.62 | 10.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.02 ms | 0 | 2029.39 | 10.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1723.17 | 12.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp_affine_translation_nearest | translated affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1846.97 | 11.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
