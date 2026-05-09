# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| rgb_to_hsv | RGB->HSV cylindrical | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 29.80 ms | 14 | 69.58 | 149.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 30.35 ms | 14 | 68.32 | 151.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 32.71 ms | 15 | 63.39 | 163.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 31.68 ms | 15 | 65.46 | 158.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 30.66 ms | 14 | 67.63 | 153.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 32.55 ms | 15 | 63.70 | 162.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 42.79 ms | 20 | 48.47 | 213.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 42.97 ms | 20 | 48.26 | 214.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 42.41 ms | 20 | 48.89 | 212.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 42.74 ms | 20 | 48.51 | 213.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 44.43 ms | 21 | 46.67 | 222.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 44.83 ms | 21 | 46.25 | 224.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 22.10 ms | 10 | 93.85 | 110.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 22.12 ms | 10 | 93.74 | 110.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 22.16 ms | 10 | 93.56 | 110.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 22.16 ms | 10 | 93.59 | 110.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 23.63 ms | 11 | 87.76 | 118.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 23.19 ms | 11 | 89.42 | 115.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 19.33 ms | 9 | 107.30 | 96.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 19.27 ms | 9 | 107.62 | 96.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 19.39 ms | 9 | 106.93 | 96.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 19.78 ms | 9 | 104.85 | 98.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 21.11 ms | 10 | 98.24 | 105.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 21.40 ms | 10 | 96.89 | 107.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 66.03 ms | 31 | 31.41 | 330.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 66.09 ms | 31 | 31.37 | 330.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 65.67 ms | 31 | 31.58 | 328.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 65.34 ms | 31 | 31.73 | 326.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 67.43 ms | 32 | 30.75 | 337.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 68.67 ms | 33 | 30.20 | 343.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 81.86 ms | 39 | 25.33 | 409.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 81.54 ms | 39 | 25.43 | 407.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 81.57 ms | 39 | 25.42 | 407.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 81.23 ms | 39 | 25.53 | 406.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 82.90 ms | 39 | 25.01 | 414.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 83.02 ms | 40 | 24.98 | 415.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 5 | 33.79 ms | 16 | 61.37 | 168.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 5 | 33.82 ms | 16 | 61.31 | 169.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 5 | 33.86 ms | 16 | 61.24 | 169.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 5 | 34.11 ms | 16 | 60.78 | 170.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 5 | 35.24 ms | 16 | 58.84 | 176.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 5 | 33.92 ms | 16 | 61.13 | 169.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 5 | 31.97 ms | 15 | 64.87 | 159.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 5 | 32.37 ms | 15 | 64.07 | 161.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 5 | 32.45 ms | 15 | 63.90 | 162.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 5 | 31.98 ms | 15 | 64.84 | 159.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 5 | 31.97 ms | 15 | 64.85 | 159.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 5 | 32.13 ms | 15 | 64.53 | 160.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 5 | 33.43 ms | 16 | 62.03 | 167.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 5 | 33.39 ms | 16 | 62.10 | 166.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 5 | 33.21 ms | 16 | 62.44 | 166.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 5 | 33.24 ms | 16 | 62.39 | 166.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 5 | 33.38 ms | 16 | 62.12 | 166.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 5 | 33.33 ms | 16 | 62.21 | 166.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 5 | 32.38 ms | 15 | 64.04 | 161.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 5 | 32.38 ms | 15 | 64.04 | 161.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 5 | 32.43 ms | 15 | 63.94 | 162.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 5 | 33.07 ms | 15 | 62.71 | 165.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 5 | 33.08 ms | 15 | 62.69 | 165.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 5 | 33.50 ms | 16 | 61.91 | 167.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
