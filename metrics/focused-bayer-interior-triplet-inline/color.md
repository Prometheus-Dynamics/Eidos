# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 20 | 8.00 ms | 3 | 259.24 | 159.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 20 | 7.87 ms | 3 | 263.47 | 157.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 20 | 8.08 ms | 3 | 256.76 | 161.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 20 | 8.10 ms | 3 | 256.00 | 162.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 20 | 8.34 ms | 4 | 248.75 | 166.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 20 | 8.86 ms | 4 | 234.12 | 177.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 20 | 7.98 ms | 3 | 259.90 | 159.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 20 | 7.92 ms | 3 | 261.92 | 158.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 20 | 8.44 ms | 4 | 245.58 | 168.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 20 | 8.41 ms | 4 | 246.54 | 168.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 20 | 8.45 ms | 4 | 245.28 | 169.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 20 | 8.61 ms | 4 | 240.93 | 172.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 20 | 7.91 ms | 3 | 262.08 | 158.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 20 | 7.84 ms | 3 | 264.36 | 156.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 20 | 8.19 ms | 3 | 253.22 | 163.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 20 | 8.33 ms | 4 | 249.02 | 166.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 20 | 8.33 ms | 4 | 248.93 | 166.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 20 | 8.53 ms | 4 | 242.96 | 170.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 20 | 7.90 ms | 3 | 262.38 | 158.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 20 | 8.05 ms | 3 | 257.67 | 160.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 20 | 8.35 ms | 4 | 248.40 | 166.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 20 | 8.18 ms | 3 | 253.54 | 163.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 20 | 8.26 ms | 3 | 251.14 | 165.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 20 | 8.41 ms | 4 | 246.63 | 168.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
