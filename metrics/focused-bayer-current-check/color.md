# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 50 | 4.45 ms | 2 | 465.83 | 222.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 50 | 4.81 ms | 2 | 431.50 | 240.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 50 | 4.45 ms | 2 | 465.98 | 222.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 50 | 4.74 ms | 2 | 437.41 | 237.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 50 | 5.02 ms | 2 | 413.08 | 250.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 50 | 4.44 ms | 2 | 466.80 | 222.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 50 | 4.93 ms | 2 | 420.73 | 246.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 50 | 4.41 ms | 2 | 469.85 | 220.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 50 | 5.91 ms | 2 | 350.95 | 295.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 50 | 5.09 ms | 2 | 407.34 | 254.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 50 | 6.17 ms | 2 | 336.14 | 308.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 50 | 5.21 ms | 2 | 397.73 | 260.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 50 | 4.98 ms | 2 | 416.59 | 248.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 50 | 4.73 ms | 2 | 438.77 | 236.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 50 | 5.05 ms | 2 | 410.55 | 252.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 50 | 4.53 ms | 2 | 457.99 | 226.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 50 | 5.09 ms | 2 | 407.44 | 254.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 50 | 4.79 ms | 2 | 433.10 | 239.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 50 | 4.90 ms | 2 | 423.35 | 244.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 50 | 4.68 ms | 2 | 443.12 | 233.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 50 | 5.93 ms | 2 | 349.97 | 296.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 50 | 4.85 ms | 2 | 427.58 | 242.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 50 | 6.05 ms | 2 | 342.76 | 302.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 50 | 5.15 ms | 2 | 402.27 | 257.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 50 | 4.93 ms | 2 | 420.56 | 246.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 50 | 4.41 ms | 2 | 470.27 | 220.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 50 | 4.91 ms | 2 | 422.55 | 245.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 50 | 4.46 ms | 2 | 465.00 | 222.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 50 | 4.87 ms | 2 | 425.84 | 243.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 50 | 4.73 ms | 2 | 438.08 | 236.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 50 | 4.95 ms | 2 | 418.60 | 247.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 50 | 4.66 ms | 2 | 445.26 | 232.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 50 | 5.78 ms | 2 | 358.50 | 289.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 50 | 4.81 ms | 2 | 431.05 | 240.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 50 | 6.02 ms | 2 | 344.45 | 301.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 50 | 5.14 ms | 2 | 403.43 | 256.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 50 | 4.49 ms | 2 | 461.49 | 224.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 50 | 4.67 ms | 2 | 443.78 | 233.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 50 | 4.71 ms | 2 | 440.00 | 235.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 50 | 4.85 ms | 2 | 427.67 | 242.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 50 | 4.98 ms | 2 | 416.40 | 248.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 50 | 4.51 ms | 2 | 459.52 | 225.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 50 | 4.98 ms | 2 | 416.79 | 248.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 50 | 4.56 ms | 2 | 454.76 | 227.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 50 | 5.91 ms | 2 | 351.05 | 295.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 50 | 5.25 ms | 2 | 394.95 | 262.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 50 | 6.28 ms | 3 | 330.01 | 314.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 50 | 5.29 ms | 2 | 391.95 | 264.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
