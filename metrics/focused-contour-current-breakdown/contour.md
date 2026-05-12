# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 30 | 11.89 ms | 5 | 174.37 | 356.76 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 30 | 11.56 ms | 5 | 179.31 | 346.93 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 30 | 9.69 ms | 4 | 214.09 | 290.57 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 30 | 9.34 ms | 4 | 222.04 | 280.17 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 30 | 5.56 ms | 2 | 372.96 | 166.80 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 30 | 5.68 ms | 2 | 364.84 | 170.51 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | R8 | R8 | Native | Native | 1920x1080 | 30 | 2.55 ms | 1 | 811.77 | 76.63 ms | 514.69 KiB | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | GREY | GREY | Native | Native | 1920x1080 | 30 | 2.35 ms | 1 | 881.13 | 70.60 ms | 514.69 KiB | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
