# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 30 | 11.50 ms | 5 | 180.25 | 345.12 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 30 | 11.59 ms | 5 | 178.99 | 347.56 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 30 | 8.95 ms | 4 | 231.58 | 268.62 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 30 | 9.00 ms | 4 | 230.28 | 270.14 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 30 | 5.46 ms | 2 | 379.67 | 163.85 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 30 | 5.47 ms | 2 | 379.15 | 164.07 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | R8 | R8 | Native | Native | 1920x1080 | 30 | 1.60 ms | 0 | 1298.33 | 47.91 ms | 253.56 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | GREY | GREY | Native | Native | 1920x1080 | 30 | 1.59 ms | 0 | 1300.74 | 47.83 ms | 253.56 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
