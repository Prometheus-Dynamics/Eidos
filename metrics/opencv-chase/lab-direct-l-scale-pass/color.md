# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 28.09 ms | 13 | 73.83 | 561.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 28.38 ms | 13 | 73.06 | 567.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 28.83 ms | 13 | 71.92 | 576.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 29.04 ms | 14 | 71.40 | 580.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 29.15 ms | 14 | 71.14 | 582.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 29.34 ms | 14 | 70.68 | 586.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
