# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 29.65 ms | 14 | 69.93 | 593.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 29.47 ms | 14 | 70.37 | 589.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 29.14 ms | 14 | 71.16 | 582.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 29.09 ms | 14 | 71.29 | 581.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 29.32 ms | 14 | 70.73 | 586.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 29.71 ms | 14 | 69.80 | 594.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 29.28 ms | 14 | 70.81 | 585.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 30.12 ms | 14 | 68.84 | 602.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 29.65 ms | 14 | 69.94 | 592.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 30.69 ms | 14 | 67.58 | 613.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 18.44 ms | 8 | 112.48 | 368.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 18.44 ms | 8 | 112.44 | 368.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 19.13 ms | 9 | 108.40 | 382.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 19.19 ms | 9 | 108.07 | 383.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 19.06 ms | 9 | 108.79 | 381.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 18.72 ms | 9 | 110.78 | 374.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 18.40 ms | 8 | 112.67 | 368.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 18.35 ms | 8 | 112.98 | 367.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 19.20 ms | 9 | 108.03 | 383.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 18.80 ms | 9 | 110.29 | 376.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 20 | 7.76 ms | 3 | 267.29 | 155.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 20 | 7.79 ms | 3 | 266.34 | 155.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 20 | 8.23 ms | 3 | 252.04 | 164.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 20 | 8.29 ms | 3 | 250.21 | 165.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 20 | 8.35 ms | 4 | 248.22 | 167.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 20 | 8.57 ms | 4 | 242.08 | 171.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 20 | 8.00 ms | 3 | 259.24 | 159.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 20 | 8.06 ms | 3 | 257.19 | 161.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 20 | 8.35 ms | 4 | 248.26 | 167.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 20 | 8.27 ms | 3 | 250.88 | 165.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 20 | 8.22 ms | 3 | 252.19 | 164.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 20 | 8.63 ms | 4 | 240.34 | 172.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 20 | 8.01 ms | 3 | 258.85 | 160.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 20 | 8.12 ms | 3 | 255.45 | 162.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 20 | 8.42 ms | 4 | 246.15 | 168.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 20 | 8.13 ms | 3 | 255.08 | 162.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 20 | 8.27 ms | 3 | 250.61 | 165.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 20 | 8.37 ms | 4 | 247.65 | 167.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 20 | 7.86 ms | 3 | 263.79 | 157.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 20 | 7.95 ms | 3 | 260.90 | 158.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 20 | 8.18 ms | 3 | 253.58 | 163.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 20 | 8.19 ms | 3 | 253.32 | 163.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 20 | 8.39 ms | 4 | 247.24 | 167.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 20 | 8.70 ms | 4 | 238.28 | 174.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
