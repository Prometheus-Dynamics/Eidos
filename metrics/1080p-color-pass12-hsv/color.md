# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 5.48 ms | 2 | 378.18 | 27.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 5.53 ms | 2 | 374.87 | 27.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 5.88 ms | 2 | 352.80 | 29.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 5.87 ms | 2 | 353.51 | 29.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 7.22 ms | 3 | 287.37 | 36.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 7.12 ms | 3 | 291.42 | 35.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
