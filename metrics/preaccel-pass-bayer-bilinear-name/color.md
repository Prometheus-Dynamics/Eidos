# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 20 | 7.83 ms | 3 | 264.89 | 156.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 20 | 7.90 ms | 3 | 262.54 | 157.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 20 | 8.20 ms | 3 | 252.73 | 164.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 20 | 8.05 ms | 3 | 257.67 | 160.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 20 | 8.10 ms | 3 | 256.04 | 161.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 20 | 8.47 ms | 4 | 244.89 | 169.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 20 | 7.71 ms | 3 | 268.98 | 154.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 20 | 7.87 ms | 3 | 263.48 | 157.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 20 | 8.13 ms | 3 | 254.93 | 162.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 20 | 8.13 ms | 3 | 255.04 | 162.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 20 | 8.26 ms | 3 | 250.94 | 165.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 20 | 8.43 ms | 4 | 246.01 | 168.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 20 | 7.72 ms | 3 | 268.52 | 154.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 20 | 7.70 ms | 3 | 269.34 | 153.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 20 | 8.23 ms | 3 | 252.05 | 164.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 20 | 8.22 ms | 3 | 252.34 | 164.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 20 | 8.26 ms | 3 | 250.93 | 165.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 20 | 8.52 ms | 4 | 243.35 | 170.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 20 | 7.84 ms | 3 | 264.39 | 156.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 20 | 7.81 ms | 3 | 265.37 | 156.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 20 | 8.12 ms | 3 | 255.42 | 162.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 20 | 8.02 ms | 3 | 258.70 | 160.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 20 | 8.15 ms | 3 | 254.46 | 162.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 20 | 8.40 ms | 4 | 246.76 | 168.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
