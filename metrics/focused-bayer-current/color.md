# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 20 | 8.83 ms | 4 | 234.77 | 176.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 20 | 8.53 ms | 4 | 243.21 | 170.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 20 | 9.82 ms | 4 | 211.19 | 196.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 20 | 8.56 ms | 4 | 242.17 | 171.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 20 | 9.72 ms | 4 | 213.29 | 194.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 20 | 9.56 ms | 4 | 216.87 | 191.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 20 | 8.58 ms | 4 | 241.59 | 171.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 20 | 8.62 ms | 4 | 240.46 | 172.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 20 | 8.90 ms | 4 | 232.89 | 178.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 20 | 9.17 ms | 4 | 226.07 | 183.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 20 | 10.28 ms | 4 | 201.80 | 205.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 20 | 9.77 ms | 4 | 212.26 | 195.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 20 | 8.51 ms | 4 | 243.57 | 170.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 20 | 9.17 ms | 4 | 226.21 | 183.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 20 | 9.07 ms | 4 | 228.57 | 181.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 20 | 8.89 ms | 4 | 233.14 | 177.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 20 | 9.17 ms | 4 | 226.01 | 183.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 20 | 9.38 ms | 4 | 221.09 | 187.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 20 | 8.33 ms | 4 | 249.06 | 166.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 20 | 8.18 ms | 3 | 253.38 | 163.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 20 | 8.30 ms | 4 | 249.88 | 165.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 20 | 8.15 ms | 3 | 254.35 | 163.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 20 | 8.16 ms | 3 | 254.19 | 163.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 20 | 8.34 ms | 4 | 248.60 | 166.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
