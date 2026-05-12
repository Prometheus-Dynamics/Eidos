# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 160 | 1.42 ms | 0 | 1457.94 | 227.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 160 | 1.43 ms | 0 | 1450.32 | 228.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 160 | 1.42 ms | 0 | 1459.52 | 227.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 160 | 1.45 ms | 0 | 1428.74 | 232.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 160 | 2.50 ms | 1 | 829.90 | 399.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 160 | 2.47 ms | 1 | 837.97 | 395.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 160 | 1.95 ms | 0 | 1062.03 | 312.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 160 | 1.95 ms | 0 | 1065.98 | 311.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 160 | 1.95 ms | 0 | 1063.32 | 312.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 160 | 1.99 ms | 0 | 1041.30 | 318.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 160 | 2.51 ms | 1 | 825.89 | 401.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 160 | 2.51 ms | 1 | 825.45 | 401.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 160 | 2.10 ms | 1 | 988.67 | 335.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 160 | 2.10 ms | 1 | 989.47 | 335.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 160 | 2.17 ms | 1 | 956.32 | 346.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 160 | 2.16 ms | 1 | 960.07 | 345.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 160 | 2.49 ms | 1 | 831.42 | 399.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 160 | 2.47 ms | 1 | 840.33 | 394.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 160 | 2.13 ms | 1 | 972.94 | 341.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 160 | 2.14 ms | 1 | 966.93 | 343.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 160 | 1.97 ms | 0 | 1053.31 | 314.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 160 | 1.97 ms | 0 | 1055.17 | 314.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 160 | 2.53 ms | 1 | 820.12 | 404.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 160 | 2.53 ms | 1 | 820.64 | 404.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
