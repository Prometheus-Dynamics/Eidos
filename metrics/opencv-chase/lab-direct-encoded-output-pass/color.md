# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 28.59 ms | 13 | 72.53 | 571.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 28.41 ms | 13 | 72.99 | 568.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 28.93 ms | 13 | 71.67 | 578.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 28.89 ms | 13 | 71.78 | 577.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 29.43 ms | 14 | 70.47 | 588.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 29.51 ms | 14 | 70.27 | 590.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 19.02 ms | 9 | 109.01 | 380.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 19.05 ms | 9 | 108.87 | 380.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 19.38 ms | 9 | 107.00 | 387.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 19.43 ms | 9 | 106.70 | 388.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 20.54 ms | 9 | 100.97 | 410.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 19.65 ms | 9 | 105.53 | 392.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
