# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 7.59 ms | 3 | 273.17 | 151.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 7.37 ms | 3 | 281.37 | 147.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 7.16 ms | 3 | 289.67 | 143.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 7.16 ms | 3 | 289.49 | 143.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 7.16 ms | 3 | 289.41 | 143.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 7.22 ms | 3 | 287.29 | 144.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 7.36 ms | 3 | 281.84 | 147.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 7.30 ms | 3 | 283.86 | 146.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 7.52 ms | 3 | 275.70 | 150.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 7.58 ms | 3 | 273.46 | 151.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 5.74 ms | 2 | 361.38 | 114.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 5.80 ms | 2 | 357.33 | 116.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 5.23 ms | 2 | 396.83 | 104.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 5.16 ms | 2 | 401.64 | 103.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 6.04 ms | 2 | 343.13 | 120.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 5.97 ms | 2 | 347.36 | 119.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 5.43 ms | 2 | 381.71 | 108.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 5.56 ms | 2 | 373.03 | 111.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 5.21 ms | 2 | 398.35 | 104.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 5.43 ms | 2 | 381.66 | 108.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 5.26 ms | 2 | 393.99 | 105.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 5.25 ms | 2 | 394.79 | 105.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 2.47 ms | 1 | 839.71 | 49.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.47 ms | 1 | 838.92 | 49.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 4.88 ms | 2 | 425.27 | 97.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 4.87 ms | 2 | 425.73 | 97.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 5.70 ms | 2 | 363.64 | 114.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 2.14 ms | 1 | 968.92 | 42.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 4.86 ms | 2 | 426.27 | 97.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 2.49 ms | 1 | 832.33 | 49.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 4.73 ms | 2 | 438.68 | 94.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 4.76 ms | 2 | 436.04 | 95.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 4.64 ms | 2 | 446.47 | 92.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 4.63 ms | 2 | 447.87 | 92.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 4.74 ms | 2 | 437.59 | 94.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 4.80 ms | 2 | 432.13 | 95.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 4.83 ms | 2 | 429.74 | 96.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 4.84 ms | 2 | 428.08 | 96.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 4.78 ms | 2 | 433.54 | 95.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 4.65 ms | 2 | 445.65 | 93.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 29.36 ms | 14 | 70.62 | 587.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 29.42 ms | 14 | 70.47 | 588.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 29.62 ms | 14 | 70.01 | 592.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 29.55 ms | 14 | 70.17 | 591.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 30.22 ms | 14 | 68.61 | 604.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 30.27 ms | 14 | 68.50 | 605.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 29.82 ms | 14 | 69.53 | 596.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 30.24 ms | 14 | 68.56 | 604.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 30.93 ms | 14 | 67.04 | 618.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 31.50 ms | 15 | 65.82 | 630.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 18.94 ms | 9 | 109.46 | 378.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 19.26 ms | 9 | 107.65 | 385.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 19.30 ms | 9 | 107.43 | 386.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 19.07 ms | 9 | 108.76 | 381.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 19.46 ms | 9 | 106.56 | 389.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 18.91 ms | 9 | 109.67 | 378.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 19.01 ms | 9 | 109.05 | 380.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 19.42 ms | 9 | 106.77 | 388.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 19.47 ms | 9 | 106.50 | 389.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 19.29 ms | 9 | 107.51 | 385.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
