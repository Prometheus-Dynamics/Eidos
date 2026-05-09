# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.66 ms | 3 | 311.48 | 33.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.83 ms | 3 | 303.79 | 34.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.68 ms | 3 | 310.64 | 33.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.81 ms | 3 | 304.50 | 34.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 5 | 9.15 ms | 4 | 226.52 | 45.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 5 | 9.13 ms | 4 | 227.01 | 45.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 7.86 ms | 3 | 263.94 | 39.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 7.09 ms | 3 | 292.50 | 35.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 7.31 ms | 3 | 283.60 | 36.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 7.28 ms | 3 | 284.84 | 36.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 7.09 ms | 3 | 292.58 | 35.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 7.31 ms | 3 | 283.61 | 36.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 11.46 ms | 5 | 180.94 | 57.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 11.02 ms | 5 | 188.18 | 55.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 11.07 ms | 5 | 187.27 | 55.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 11.03 ms | 5 | 187.96 | 55.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 11.77 ms | 5 | 176.23 | 58.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 11.39 ms | 5 | 182.03 | 56.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 5.78 ms | 2 | 358.67 | 28.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 5.82 ms | 2 | 356.21 | 29.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 2.57 ms | 1 | 808.36 | 12.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 2.48 ms | 1 | 837.14 | 12.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 5.04 ms | 2 | 411.83 | 25.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 4.82 ms | 2 | 430.20 | 24.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 4.64 ms | 2 | 447.20 | 23.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 4.65 ms | 2 | 445.76 | 23.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 4.61 ms | 2 | 449.38 | 23.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 4.86 ms | 2 | 426.93 | 24.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 4.89 ms | 2 | 423.96 | 24.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 4.68 ms | 2 | 443.54 | 23.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 51.88 ms | 25 | 39.97 | 259.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 51.78 ms | 24 | 40.04 | 258.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 52.72 ms | 25 | 39.33 | 263.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 52.35 ms | 25 | 39.61 | 261.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 54.13 ms | 26 | 38.31 | 270.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 54.88 ms | 26 | 37.78 | 274.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 53.78 ms | 25 | 38.56 | 268.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 53.54 ms | 25 | 38.73 | 267.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 53.85 ms | 25 | 38.51 | 269.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 53.73 ms | 25 | 38.59 | 268.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 55.65 ms | 26 | 37.26 | 278.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 55.33 ms | 26 | 37.47 | 276.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 5 | 28.94 ms | 13 | 71.65 | 144.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 5 | 28.92 ms | 13 | 71.70 | 144.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 5 | 28.68 ms | 13 | 72.31 | 143.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 5 | 29.98 ms | 14 | 69.16 | 149.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 5 | 30.04 ms | 14 | 69.03 | 150.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 5 | 29.72 ms | 14 | 69.76 | 148.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 5 | 28.85 ms | 13 | 71.87 | 144.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 5 | 29.13 ms | 14 | 71.18 | 145.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 5 | 28.94 ms | 13 | 71.65 | 144.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 5 | 28.90 ms | 13 | 71.75 | 144.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 5 | 29.64 ms | 14 | 69.96 | 148.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 5 | 29.55 ms | 14 | 70.17 | 147.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 5 | 29.08 ms | 14 | 71.31 | 145.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 5 | 28.81 ms | 13 | 71.98 | 144.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 5 | 28.96 ms | 13 | 71.60 | 144.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 5 | 28.93 ms | 13 | 71.68 | 144.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 5 | 30.18 ms | 14 | 68.70 | 150.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 5 | 29.70 ms | 14 | 69.83 | 148.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 5 | 28.86 ms | 13 | 71.85 | 144.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 5 | 28.83 ms | 13 | 71.93 | 144.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 5 | 28.82 ms | 13 | 71.95 | 144.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 5 | 28.88 ms | 13 | 71.81 | 144.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 5 | 29.56 ms | 14 | 70.14 | 147.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 5 | 29.56 ms | 14 | 70.16 | 147.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
