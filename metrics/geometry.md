# Eidos geometry Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| resize_nearest | nearest-neighbor resampling | R8 | R8 | Native | Native | 640x480 | 1 | 938.83 us | 3 | 327.21 | 938.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | GREY | GREY | Native | Native | 640x480 | 1 | 935.36 us | 3 | 328.43 | 935.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | RG24 | RG24 | Native | Native | 640x480 | 1 | 988.13 us | 3 | 310.89 | 988.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | RGB3 | RGB3 | Native | Native | 640x480 | 1 | 935.21 us | 3 | 328.48 | 935.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | BGR3 | BGR3 | Native | Native | 640x480 | 1 | 939.14 us | 3 | 327.11 | 939.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | BG24 | BG24 | Native | Native | 640x480 | 1 | 938.37 us | 3 | 327.37 | 938.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | RGBA | RGBA | Native | Native | 640x480 | 1 | 929.52 us | 3 | 330.49 | 929.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | BGRA | BGRA | Native | Native | 640x480 | 1 | 928.76 us | 3 | 330.76 | 928.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | R8 | R8 | Native | n/a | 640x480 | 1 | 4.92 ms | 16 | 62.44 | 4.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | GREY | GREY | Native | n/a | 640x480 | 1 | 4.56 ms | 14 | 67.38 | 4.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | RG24 | RG24 | Native | n/a | 640x480 | 1 | 4.28 ms | 13 | 71.75 | 4.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | RGB3 | RGB3 | Native | n/a | 640x480 | 1 | 4.34 ms | 14 | 70.86 | 4.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | BGR3 | BGR3 | Native | n/a | 640x480 | 1 | 4.38 ms | 14 | 70.11 | 4.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | BG24 | BG24 | Native | n/a | 640x480 | 1 | 4.21 ms | 13 | 73.03 | 4.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | RGBA | RGBA | Native | n/a | 640x480 | 1 | 4.12 ms | 13 | 74.54 | 4.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | BGRA | BGRA | Native | n/a | 640x480 | 1 | 4.20 ms | 13 | 73.16 | 4.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | R8 | R8 | Native | n/a | 640x480 | 1 | 3.75 ms | 12 | 81.90 | 3.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | GREY | GREY | Native | n/a | 640x480 | 1 | 3.73 ms | 12 | 82.34 | 3.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | RG24 | RG24 | Native | n/a | 640x480 | 1 | 3.71 ms | 12 | 82.86 | 3.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | RGB3 | RGB3 | Native | n/a | 640x480 | 1 | 3.67 ms | 11 | 83.59 | 3.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | BGR3 | BGR3 | Native | n/a | 640x480 | 1 | 3.68 ms | 11 | 83.54 | 3.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | BG24 | BG24 | Native | n/a | 640x480 | 1 | 3.72 ms | 12 | 82.54 | 3.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | RGBA | RGBA | Native | n/a | 640x480 | 1 | 3.69 ms | 12 | 83.21 | 3.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | BGRA | BGRA | Native | n/a | 640x480 | 1 | 4.13 ms | 13 | 74.45 | 4.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | R8 | R8 | Native | n/a | 640x480 | 1 | 3.69 ms | 12 | 83.33 | 3.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | GREY | GREY | Native | n/a | 640x480 | 1 | 3.73 ms | 12 | 82.33 | 3.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | RG24 | RG24 | Native | n/a | 640x480 | 1 | 3.58 ms | 11 | 85.74 | 3.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | RGB3 | RGB3 | Native | n/a | 640x480 | 1 | 3.59 ms | 11 | 85.62 | 3.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | BGR3 | BGR3 | Native | n/a | 640x480 | 1 | 3.60 ms | 11 | 85.27 | 3.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | BG24 | BG24 | Native | n/a | 640x480 | 1 | 4.13 ms | 13 | 74.43 | 4.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | RGBA | RGBA | Native | n/a | 640x480 | 1 | 3.69 ms | 12 | 83.31 | 3.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | BGRA | BGRA | Native | n/a | 640x480 | 1 | 3.58 ms | 11 | 85.73 | 3.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | R8 | R8 | Native | n/a | 640x480 | 1 | 5.79 ms | 18 | 53.10 | 5.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | GREY | GREY | Native | n/a | 640x480 | 1 | 5.88 ms | 19 | 52.23 | 5.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | RG24 | RG24 | Native | n/a | 640x480 | 1 | 5.94 ms | 19 | 51.74 | 5.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | RGB3 | RGB3 | Native | n/a | 640x480 | 1 | 5.89 ms | 19 | 52.16 | 5.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | BGR3 | BGR3 | Native | n/a | 640x480 | 1 | 5.85 ms | 19 | 52.54 | 5.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | BG24 | BG24 | Native | n/a | 640x480 | 1 | 5.99 ms | 19 | 51.29 | 5.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | RGBA | RGBA | Native | n/a | 640x480 | 1 | 5.99 ms | 19 | 51.27 | 5.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | BGRA | BGRA | Native | n/a | 640x480 | 1 | 5.96 ms | 19 | 51.52 | 5.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | R8 | R8 | Native | n/a | 640x480 | 1 | 6.32 ms | 20 | 48.63 | 6.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | GREY | GREY | Native | n/a | 640x480 | 1 | 6.62 ms | 21 | 46.38 | 6.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | RG24 | RG24 | Native | n/a | 640x480 | 1 | 6.50 ms | 21 | 47.24 | 6.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | RGB3 | RGB3 | Native | n/a | 640x480 | 1 | 6.54 ms | 21 | 46.95 | 6.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | BGR3 | BGR3 | Native | n/a | 640x480 | 1 | 6.10 ms | 19 | 50.36 | 6.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | BG24 | BG24 | Native | n/a | 640x480 | 1 | 7.08 ms | 23 | 43.40 | 7.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | RGBA | RGBA | Native | n/a | 640x480 | 1 | 6.18 ms | 20 | 49.69 | 6.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | BGRA | BGRA | Native | n/a | 640x480 | 1 | 6.23 ms | 20 | 49.33 | 6.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | R8 | R8 | Native | Native | 1280x720 | 1 | 2.85 ms | 3 | 323.69 | 2.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | GREY | GREY | Native | Native | 1280x720 | 1 | 2.84 ms | 3 | 325.03 | 2.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | RG24 | RG24 | Native | Native | 1280x720 | 1 | 2.88 ms | 3 | 319.61 | 2.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | RGB3 | RGB3 | Native | Native | 1280x720 | 1 | 3.03 ms | 3 | 304.17 | 3.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | BGR3 | BGR3 | Native | Native | 1280x720 | 1 | 2.93 ms | 3 | 314.99 | 2.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | BG24 | BG24 | Native | Native | 1280x720 | 1 | 2.91 ms | 3 | 317.22 | 2.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | RGBA | RGBA | Native | Native | 1280x720 | 1 | 2.96 ms | 3 | 310.88 | 2.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | BGRA | BGRA | Native | Native | 1280x720 | 1 | 3.00 ms | 3 | 307.03 | 3.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | R8 | R8 | Native | n/a | 1280x720 | 1 | 12.26 ms | 13 | 75.17 | 12.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | GREY | GREY | Native | n/a | 1280x720 | 1 | 12.41 ms | 13 | 74.25 | 12.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | RG24 | RG24 | Native | n/a | 1280x720 | 1 | 12.41 ms | 13 | 74.26 | 12.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | RGB3 | RGB3 | Native | n/a | 1280x720 | 1 | 12.57 ms | 13 | 73.33 | 12.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | BGR3 | BGR3 | Native | n/a | 1280x720 | 1 | 12.39 ms | 13 | 74.39 | 12.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | BG24 | BG24 | Native | n/a | 1280x720 | 1 | 12.36 ms | 13 | 74.53 | 12.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | RGBA | RGBA | Native | n/a | 1280x720 | 1 | 12.21 ms | 13 | 75.51 | 12.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | BGRA | BGRA | Native | n/a | 1280x720 | 1 | 12.35 ms | 13 | 74.60 | 12.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | R8 | R8 | Native | n/a | 1280x720 | 1 | 11.15 ms | 12 | 82.67 | 11.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | GREY | GREY | Native | n/a | 1280x720 | 1 | 11.04 ms | 11 | 83.50 | 11.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | RG24 | RG24 | Native | n/a | 1280x720 | 1 | 11.15 ms | 12 | 82.67 | 11.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | RGB3 | RGB3 | Native | n/a | 1280x720 | 1 | 11.09 ms | 12 | 83.11 | 11.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | BGR3 | BGR3 | Native | n/a | 1280x720 | 1 | 10.94 ms | 11 | 84.22 | 10.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | BG24 | BG24 | Native | n/a | 1280x720 | 1 | 11.25 ms | 12 | 81.95 | 11.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | RGBA | RGBA | Native | n/a | 1280x720 | 1 | 10.72 ms | 11 | 86.00 | 10.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | BGRA | BGRA | Native | n/a | 1280x720 | 1 | 11.58 ms | 12 | 79.59 | 11.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | R8 | R8 | Native | n/a | 1280x720 | 1 | 10.77 ms | 11 | 85.55 | 10.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | GREY | GREY | Native | n/a | 1280x720 | 1 | 10.73 ms | 11 | 85.88 | 10.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | RG24 | RG24 | Native | n/a | 1280x720 | 1 | 11.50 ms | 12 | 80.11 | 11.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1280x720 | 1 | 11.35 ms | 12 | 81.18 | 11.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1280x720 | 1 | 11.40 ms | 12 | 80.84 | 11.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | BG24 | BG24 | Native | n/a | 1280x720 | 1 | 10.73 ms | 11 | 85.90 | 10.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | RGBA | RGBA | Native | n/a | 1280x720 | 1 | 10.80 ms | 11 | 85.30 | 10.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | BGRA | BGRA | Native | n/a | 1280x720 | 1 | 10.65 ms | 11 | 86.56 | 10.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | R8 | R8 | Native | n/a | 1280x720 | 1 | 18.47 ms | 20 | 49.91 | 18.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | GREY | GREY | Native | n/a | 1280x720 | 1 | 18.06 ms | 19 | 51.04 | 18.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | RG24 | RG24 | Native | n/a | 1280x720 | 1 | 18.40 ms | 19 | 50.08 | 18.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | RGB3 | RGB3 | Native | n/a | 1280x720 | 1 | 17.19 ms | 18 | 53.60 | 17.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | BGR3 | BGR3 | Native | n/a | 1280x720 | 1 | 17.07 ms | 18 | 53.98 | 17.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | BG24 | BG24 | Native | n/a | 1280x720 | 1 | 17.08 ms | 18 | 53.96 | 17.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | RGBA | RGBA | Native | n/a | 1280x720 | 1 | 17.13 ms | 18 | 53.81 | 17.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | BGRA | BGRA | Native | n/a | 1280x720 | 1 | 20.12 ms | 21 | 45.81 | 20.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | R8 | R8 | Native | n/a | 1280x720 | 1 | 18.64 ms | 20 | 49.44 | 18.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | GREY | GREY | Native | n/a | 1280x720 | 1 | 18.22 ms | 19 | 50.58 | 18.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | RG24 | RG24 | Native | n/a | 1280x720 | 1 | 18.62 ms | 20 | 49.49 | 18.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | RGB3 | RGB3 | Native | n/a | 1280x720 | 1 | 18.60 ms | 20 | 49.54 | 18.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | BGR3 | BGR3 | Native | n/a | 1280x720 | 1 | 17.92 ms | 19 | 51.42 | 17.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | BG24 | BG24 | Native | n/a | 1280x720 | 1 | 18.08 ms | 19 | 50.99 | 18.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | RGBA | RGBA | Native | n/a | 1280x720 | 1 | 18.07 ms | 19 | 51.00 | 18.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | BGRA | BGRA | Native | n/a | 1280x720 | 1 | 17.33 ms | 18 | 53.18 | 17.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | R8 | R8 | Native | Native | 1920x1080 | 1 | 6.38 ms | 3 | 325.20 | 6.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | GREY | GREY | Native | Native | 1920x1080 | 1 | 6.29 ms | 3 | 329.81 | 6.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | RG24 | RG24 | Native | Native | 1920x1080 | 1 | 6.35 ms | 3 | 326.37 | 6.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | RGB3 | RGB3 | Native | Native | 1920x1080 | 1 | 6.47 ms | 3 | 320.43 | 6.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | BGR3 | BGR3 | Native | Native | 1920x1080 | 1 | 6.51 ms | 3 | 318.72 | 6.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | BG24 | BG24 | Native | Native | 1920x1080 | 1 | 6.39 ms | 3 | 324.41 | 6.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | RGBA | RGBA | Native | Native | 1920x1080 | 1 | 6.28 ms | 3 | 330.39 | 6.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| resize_nearest | nearest-neighbor resampling | BGRA | BGRA | Native | Native | 1920x1080 | 1 | 6.31 ms | 3 | 328.40 | 6.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | R8 | R8 | Native | n/a | 1920x1080 | 1 | 27.19 ms | 13 | 76.27 | 27.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | GREY | GREY | Native | n/a | 1920x1080 | 1 | 27.51 ms | 13 | 75.37 | 27.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | RG24 | RG24 | Native | n/a | 1920x1080 | 1 | 27.89 ms | 13 | 74.36 | 27.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 1 | 27.43 ms | 13 | 75.60 | 27.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 1 | 27.66 ms | 13 | 74.96 | 27.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | BG24 | BG24 | Native | n/a | 1920x1080 | 1 | 27.51 ms | 13 | 75.37 | 27.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | RGBA | RGBA | Native | n/a | 1920x1080 | 1 | 27.32 ms | 13 | 75.89 | 27.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rotate | frame rotation copy | BGRA | BGRA | Native | n/a | 1920x1080 | 1 | 27.20 ms | 13 | 76.22 | 27.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | R8 | R8 | Native | n/a | 1920x1080 | 1 | 24.63 ms | 11 | 84.17 | 24.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | GREY | GREY | Native | n/a | 1920x1080 | 1 | 24.65 ms | 11 | 84.12 | 24.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | RG24 | RG24 | Native | n/a | 1920x1080 | 1 | 25.46 ms | 12 | 81.46 | 25.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 1 | 25.26 ms | 12 | 82.11 | 25.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 1 | 25.33 ms | 12 | 81.87 | 25.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | BG24 | BG24 | Native | n/a | 1920x1080 | 1 | 24.50 ms | 11 | 84.62 | 24.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | RGBA | RGBA | Native | n/a | 1920x1080 | 1 | 24.49 ms | 11 | 84.66 | 24.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flip | frame flip copy | BGRA | BGRA | Native | n/a | 1920x1080 | 1 | 24.99 ms | 12 | 82.98 | 24.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | R8 | R8 | Native | n/a | 1920x1080 | 1 | 24.14 ms | 11 | 85.90 | 24.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | GREY | GREY | Native | n/a | 1920x1080 | 1 | 24.34 ms | 11 | 85.18 | 24.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | RG24 | RG24 | Native | n/a | 1920x1080 | 1 | 23.84 ms | 11 | 86.98 | 23.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | RGB3 | RGB3 | Native | n/a | 1920x1080 | 1 | 23.85 ms | 11 | 86.95 | 23.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | BGR3 | BGR3 | Native | n/a | 1920x1080 | 1 | 23.78 ms | 11 | 87.21 | 23.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | BG24 | BG24 | Native | n/a | 1920x1080 | 1 | 24.38 ms | 11 | 85.06 | 24.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | RGBA | RGBA | Native | n/a | 1920x1080 | 1 | 23.82 ms | 11 | 87.06 | 23.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| crop | rectangular crop copy | BGRA | BGRA | Native | n/a | 1920x1080 | 1 | 24.05 ms | 11 | 86.22 | 24.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | R8 | R8 | Native | n/a | 1920x1080 | 1 | 38.97 ms | 18 | 53.22 | 38.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | GREY | GREY | Native | n/a | 1920x1080 | 1 | 38.79 ms | 18 | 53.45 | 38.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | RG24 | RG24 | Native | n/a | 1920x1080 | 1 | 41.00 ms | 19 | 50.58 | 41.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 1 | 39.51 ms | 19 | 52.48 | 39.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 1 | 38.88 ms | 18 | 53.34 | 38.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | BG24 | BG24 | Native | n/a | 1920x1080 | 1 | 38.97 ms | 18 | 53.20 | 38.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | RGBA | RGBA | Native | n/a | 1920x1080 | 1 | 37.57 ms | 18 | 55.19 | 37.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | point-map nearest remap | BGRA | BGRA | Native | n/a | 1920x1080 | 1 | 38.45 ms | 18 | 53.92 | 38.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | R8 | R8 | Native | n/a | 1920x1080 | 1 | 40.56 ms | 19 | 51.12 | 40.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | GREY | GREY | Native | n/a | 1920x1080 | 1 | 40.51 ms | 19 | 51.19 | 40.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | RG24 | RG24 | Native | n/a | 1920x1080 | 1 | 40.59 ms | 19 | 51.09 | 40.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | RGB3 | RGB3 | Native | n/a | 1920x1080 | 1 | 39.99 ms | 19 | 51.85 | 39.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | BGR3 | BGR3 | Native | n/a | 1920x1080 | 1 | 41.62 ms | 20 | 49.82 | 41.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | BG24 | BG24 | Native | n/a | 1920x1080 | 1 | 41.43 ms | 19 | 50.05 | 41.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | RGBA | RGBA | Native | n/a | 1920x1080 | 1 | 41.06 ms | 19 | 50.50 | 41.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | affine nearest warp | BGRA | BGRA | Native | n/a | 1920x1080 | 1 | 38.26 ms | 18 | 54.20 | 38.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
