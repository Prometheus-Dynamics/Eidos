# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| rgb_to_hsv | RGB->HSV cylindrical | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 24.85 ms | 11 | 83.43 | 124.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 24.82 ms | 11 | 83.53 | 124.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 26.93 ms | 12 | 76.99 | 134.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 26.88 ms | 12 | 77.13 | 134.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 25.87 ms | 12 | 80.15 | 129.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 27.70 ms | 13 | 74.85 | 138.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 23.48 ms | 11 | 88.32 | 117.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 23.54 ms | 11 | 88.10 | 117.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 23.37 ms | 11 | 88.73 | 116.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 23.41 ms | 11 | 88.59 | 117.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 24.57 ms | 11 | 84.41 | 122.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 25.14 ms | 12 | 82.47 | 125.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 22.04 ms | 10 | 94.08 | 110.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 22.24 ms | 10 | 93.23 | 111.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 22.15 ms | 10 | 93.62 | 110.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 22.21 ms | 10 | 93.35 | 111.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 22.85 ms | 11 | 90.73 | 114.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 22.77 ms | 10 | 91.06 | 113.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 19.32 ms | 9 | 107.30 | 96.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 19.25 ms | 9 | 107.73 | 96.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 19.23 ms | 9 | 107.82 | 96.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 19.34 ms | 9 | 107.20 | 96.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 20.37 ms | 9 | 101.82 | 101.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 21.06 ms | 10 | 98.45 | 105.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 63.19 ms | 30 | 32.82 | 315.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 62.72 ms | 30 | 33.06 | 313.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 62.20 ms | 29 | 33.34 | 311.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 61.69 ms | 29 | 33.61 | 308.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 63.33 ms | 30 | 32.74 | 316.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 63.97 ms | 30 | 32.42 | 319.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 58.55 ms | 28 | 35.41 | 292.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 58.34 ms | 28 | 35.54 | 291.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 58.57 ms | 28 | 35.40 | 292.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 58.47 ms | 28 | 35.46 | 292.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 60.89 ms | 29 | 34.06 | 304.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 60.94 ms | 29 | 34.03 | 304.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 5 | 33.34 ms | 16 | 62.19 | 166.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 5 | 33.51 ms | 16 | 61.88 | 167.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 5 | 33.81 ms | 16 | 61.34 | 169.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 5 | 33.36 ms | 16 | 62.15 | 166.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 5 | 33.80 ms | 16 | 61.36 | 168.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 5 | 33.53 ms | 16 | 61.85 | 167.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 5 | 31.63 ms | 15 | 65.56 | 158.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 5 | 31.58 ms | 15 | 65.67 | 157.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 5 | 31.62 ms | 15 | 65.58 | 158.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 5 | 31.88 ms | 15 | 65.05 | 159.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 5 | 31.67 ms | 15 | 65.48 | 158.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 5 | 31.78 ms | 15 | 65.24 | 158.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 5 | 32.60 ms | 15 | 63.61 | 162.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 5 | 33.02 ms | 15 | 62.80 | 165.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 5 | 32.77 ms | 15 | 63.28 | 163.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 5 | 32.64 ms | 15 | 63.53 | 163.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 5 | 32.76 ms | 15 | 63.29 | 163.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 5 | 32.78 ms | 15 | 63.26 | 163.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 5 | 32.03 ms | 15 | 64.73 | 160.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 5 | 32.00 ms | 15 | 64.80 | 160.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 5 | 32.11 ms | 15 | 64.58 | 160.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 5 | 32.04 ms | 15 | 64.71 | 160.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 5 | 32.08 ms | 15 | 64.63 | 160.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 5 | 32.14 ms | 15 | 64.51 | 160.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
