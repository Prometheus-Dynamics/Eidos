# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 30 | 2.68 ms | 1 | 775.16 | 80.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 30 | 2.38 ms | 1 | 872.42 | 71.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 30 | 2.67 ms | 1 | 776.62 | 80.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 30 | 2.45 ms | 1 | 846.09 | 73.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 30 | 2.68 ms | 1 | 773.92 | 80.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 30 | 2.29 ms | 1 | 904.43 | 68.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 30 | 2.71 ms | 1 | 766.08 | 81.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 30 | 2.33 ms | 1 | 891.51 | 69.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 30 | 3.01 ms | 1 | 689.56 | 90.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 30 | 2.58 ms | 1 | 803.52 | 77.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 30 | 3.03 ms | 1 | 683.49 | 91.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 30 | 2.64 ms | 1 | 786.80 | 79.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 30 | 5.00 ms | 2 | 414.52 | 150.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 30 | 4.36 ms | 2 | 475.14 | 130.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 30 | 5.00 ms | 2 | 414.72 | 150.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 30 | 4.53 ms | 2 | 457.80 | 135.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 30 | 5.01 ms | 2 | 413.58 | 150.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 30 | 4.67 ms | 2 | 443.59 | 140.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 30 | 4.98 ms | 2 | 416.23 | 149.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 30 | 4.78 ms | 2 | 433.58 | 143.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 30 | 5.79 ms | 2 | 358.26 | 173.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 30 | 4.82 ms | 2 | 430.45 | 144.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 30 | 6.08 ms | 2 | 341.13 | 182.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 30 | 5.09 ms | 2 | 407.06 | 152.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 30 | 5.15 ms | 2 | 402.60 | 154.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 30 | 4.42 ms | 2 | 468.86 | 132.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 30 | 5.06 ms | 2 | 409.87 | 151.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 30 | 4.41 ms | 2 | 470.41 | 132.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 30 | 5.04 ms | 2 | 411.41 | 151.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 30 | 4.78 ms | 2 | 433.40 | 143.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 30 | 4.99 ms | 2 | 415.25 | 149.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 30 | 4.76 ms | 2 | 436.07 | 142.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 30 | 5.68 ms | 2 | 364.78 | 170.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 30 | 4.79 ms | 2 | 433.06 | 143.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 30 | 6.45 ms | 3 | 321.43 | 193.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 30 | 5.19 ms | 2 | 399.74 | 155.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 30 | 5.20 ms | 2 | 398.47 | 156.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 30 | 4.73 ms | 2 | 437.97 | 142.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 30 | 5.22 ms | 2 | 397.01 | 156.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 30 | 4.62 ms | 2 | 448.71 | 138.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 30 | 5.30 ms | 2 | 391.61 | 158.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 30 | 4.51 ms | 2 | 459.56 | 135.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 30 | 5.24 ms | 2 | 395.77 | 157.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 30 | 4.44 ms | 2 | 466.92 | 133.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 30 | 6.17 ms | 2 | 336.02 | 185.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 30 | 5.24 ms | 2 | 395.92 | 157.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 30 | 6.27 ms | 3 | 330.70 | 188.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 30 | 5.47 ms | 2 | 379.42 | 163.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
