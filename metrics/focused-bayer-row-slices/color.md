# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 20 | 9.33 ms | 4 | 222.24 | 186.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 20 | 9.20 ms | 4 | 225.44 | 183.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 20 | 9.36 ms | 4 | 221.53 | 187.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 20 | 9.61 ms | 4 | 215.89 | 192.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 20 | 9.26 ms | 4 | 223.93 | 185.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 20 | 9.77 ms | 4 | 212.20 | 195.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 20 | 9.22 ms | 4 | 224.85 | 184.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 20 | 9.31 ms | 4 | 222.81 | 186.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 20 | 9.56 ms | 4 | 216.98 | 191.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 20 | 9.36 ms | 4 | 221.64 | 187.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 20 | 9.46 ms | 4 | 219.19 | 189.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 20 | 9.62 ms | 4 | 215.47 | 192.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 20 | 9.26 ms | 4 | 224.04 | 185.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 20 | 9.23 ms | 4 | 224.59 | 184.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 20 | 9.41 ms | 4 | 220.33 | 188.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 20 | 9.40 ms | 4 | 220.55 | 188.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 20 | 9.44 ms | 4 | 219.58 | 188.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 20 | 9.88 ms | 4 | 209.79 | 197.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 20 | 9.14 ms | 4 | 226.97 | 182.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 20 | 9.10 ms | 4 | 227.80 | 182.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 20 | 9.30 ms | 4 | 222.99 | 185.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 20 | 9.29 ms | 4 | 223.15 | 185.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 20 | 9.38 ms | 4 | 221.08 | 187.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 20 | 9.72 ms | 4 | 213.33 | 194.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
